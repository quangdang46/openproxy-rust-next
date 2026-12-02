//! Gemini Web request-contract guards — `isForcingToolChoice`,
//! `requestsThinkingBudget`, `checkGeminiWebUnsupportedControls`.
//!
//! Real-Rust port of 9router `open-sse/executors/gemini-web/capabilities.js`,
//! migrated off the rust-anything JS-semantics scaffold. Reference behavior:
//! the JS wrapper at `js/9router/open-sse/executors/gemini-web/capabilities.js`
//! (which already delegates to this crate's `napi-compat` bridge).
//!
//! gemini-web is not an API client: it types one flat prompt into the
//! gemini.google.com `.ql-editor` contenteditable. There is no JSON request
//! body on the wire, so two OpenAI controls are structurally impossible:
//!
//!   • `reasoning_effort` above `"none"`/`"minimal"` — no field exists to
//!     carry a thinking budget.
//!   • a forcing `tool_choice` (`"required"`, `"any"`, or a named function) —
//!     tool support is prompt-emulated and best-effort only.
//!
//! Deliberately NOT rejected (already satisfied or already working):
//! `reasoning_effort: "none" | "minimal"`, `tool_choice: "auto" | "none"`,
//! and plain `tools[]`.
//!
//! The API boundary is plain `serde_json::Value` — every real call site
//! passes an already-parsed OpenAI-shaped request body.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (468 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON values only.** The scaffold interprets wire-marker
//!   objects (`$undefined`, `$num`, `$bigint`, `$utf16`, `$utf16obj`,
//!   `$map`, `$set`, `$date`, `$buffer`, `$bytes`) as JS values. The typed
//!   API sees them as ordinary objects, so marker-encoded strings/objects
//!   that would coerce differently are unrepresentable. Markers are
//!   `index.cjs` wire artifacts; production callers pass parsed JSON.
//! - **Non-string scalars.** JS `typeof`/`instanceof` coercions of numbers,
//!   booleans, `null`, boxed primitives, etc. collapse to the same
//!   `false`/`None` outcomes the plain-JSON path produces — verified in
//!   `tests/recorded.rs`.
//! - **Unicode casing/trimming.** `normalize_string` uses the JS `trim()`
//!   whitespace set (White_Space + LineTerminator + `\uFEFF`, which Rust's
//!   `char::is_whitespace` omits) and `to_lowercase`/`toLowerCase` default
//!   Unicode case mapping. Lone surrogates are unrepresentable in Rust
//!   `String`s.
//! - **Return shape.** `checkGeminiWebUnsupportedControls` returns
//!   `{param, message} | null` in JS; the typed API returns
//!   `Option<UnsupportedControl>` with `&'static str` fields — the two
//!   violation messages are fixed literals.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/open-sse/executors/gemini-web/capabilities.js`
//! keep working during the JS→Rust transition. They are slated for
//! deletion — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module (src/napi.rs) retains the
// scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::Value;

/// JS `String.prototype.trim` whitespace set: Unicode `White_Space` +
/// LineTerminator plus `\uFEFF` (ZWNBSP, which Rust's `char::is_whitespace`
/// does not treat as whitespace).
fn is_js_ws(c: char) -> bool {
    c.is_whitespace() || c == '\u{FEFF}'
}

/// Port of the scaffold's `normalizeString`: string →
/// `trim().toLowerCase()`, empty/missing → `None`. Non-strings → `None`
/// (JS `typeof value !== "string"`).
fn normalize_string(v: &Value) -> Option<String> {
    let Value::String(s) = v else {
        return None;
    };
    let t = s.trim_matches(is_js_ws);
    if t.is_empty() {
        return None;
    }
    Some(t.to_lowercase())
}

/// `isForcingToolChoice(toolChoice)` → `bool`.
///
/// True for `"required"`/`"any"` (normalized), or for an object whose
/// `type` member normalizes to `"function"`/`"tool"`/`"any"`. `"auto"`,
/// `"none"`, arrays, and every unrecognized shape are non-forcing — the
/// guard only blocks contracts it is certain gemini-web cannot keep.
pub fn is_forcing_tool_choice(tool_choice: &Value) -> bool {
    // Any string input decides immediately (JS `normalizeString` branch).
    if let Some(s) = normalize_string(tool_choice) {
        return matches!(s.as_str(), "required" | "any");
    }
    // `toolChoice && typeof toolChoice === "object" && !Array.isArray(...)`
    // — plain JSON objects only; arrays and scalars are excluded.
    if let Value::Object(_) = tool_choice
        && let Some(t) = tool_choice.get("type")
        && let Some(s) = normalize_string(t)
    {
        return matches!(s.as_str(), "function" | "tool" | "any");
    }
    false
}

/// `requestsThinkingBudget(reasoningEffort)` → `bool`.
///
/// True when the effort normalizes to anything other than `"none"` or
/// `"minimal"` — including unrecognized strings (the guard fails closed:
/// an effort it doesn't recognize is treated as demanding budget).
/// Non-strings → `false`.
pub fn requests_thinking_budget(reasoning_effort: &Value) -> bool {
    match normalize_string(reasoning_effort) {
        None => false,
        Some(s) => !matches!(s.as_str(), "none" | "minimal"),
    }
}

/// A single unsupported-control violation, mirroring the JS
/// `{param, message}` shape. Both fields are fixed literals — there is
/// exactly one message per `param`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedControl {
    /// The offending request-body field (`"reasoning_effort"` or
    /// `"tool_choice"`).
    pub param: &'static str,
    /// Human-readable explanation for the 400 response.
    pub message: &'static str,
}

const REASONING_EFFORT_MESSAGE: &str = "Model provider \"gemini-web\" does not support \
     \"reasoning_effort\". It drives the \
     gemini.google.com web UI through a typed prompt and has no thinking-budget control \
     to set, so any effort above \"minimal\" would be silently ignored. Remove \
     \"reasoning_effort\" (or send \"none\"/\"minimal\") or route to a reasoning-capable \
     model.";

const TOOL_CHOICE_MESSAGE: &str = "Model provider \"gemini-web\" cannot guarantee a forced tool call. Its tool support \
     is prompt-emulated — the model is asked to emit a tool block and may answer with \
     prose instead — so \"tool_choice\" values that require one (\"required\", \"any\", \
     or a named function) cannot be honored. Use \"auto\" to keep best-effort tool \
     calling, or route to a model with native function calling.";

/// `checkGeminiWebUnsupportedControls(body)` → `Option<UnsupportedControl>`.
///
/// Inspects an OpenAI-shaped request body for controls gemini-web cannot
/// honor; returns the first violation (`reasoning_effort` checked before
/// `tool_choice`, matching the JS original) or `None` when servable.
///
/// JS semantics preserved: non-object bodies (and `null`) return `None`;
/// member lookup reads only own enumerable properties via `Value::get`,
/// so arrays and member-less objects yield `Null` defaults → `None`.
pub fn check_gemini_web_unsupported_controls(body: &Value) -> Option<UnsupportedControl> {
    // `if (!body || typeof body !== "object") return null` — in JS arrays
    // are objects but member access on them yields `undefined`; the plain
    // `Value::get(&str)` path reproduces that (arrays have no string keys).
    let is_obj = matches!(body, Value::Object(_) | Value::Array(_));
    if !is_obj {
        return None;
    }
    let effort = body.get("reasoning_effort").unwrap_or(&Value::Null);
    if requests_thinking_budget(effort) {
        return Some(UnsupportedControl {
            param: "reasoning_effort",
            message: REASONING_EFFORT_MESSAGE,
        });
    }
    let tool_choice = body.get("tool_choice").unwrap_or(&Value::Null);
    if is_forcing_tool_choice(tool_choice) {
        return Some(UnsupportedControl {
            param: "tool_choice",
            message: TOOL_CHOICE_MESSAGE,
        });
    }
    None
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
