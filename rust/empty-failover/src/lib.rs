//! Stream-empty failover detection — the synchronous half of
//! `open-sse/services/emptyFailover.js`.
//!
//! Real-Rust port, migrated off the rust-anything JS-semantics
//! scaffold. Reference behavior:
//! `js/9router/open-sse/services/emptyFailover.js` (the JS wrapper
//! delegates the four sync exports here via
//! `rust/empty-failover/index.cjs`; `peekStreamForContent` /
//! `reconstructStream` stay JS-side because they are stream APIs).
//!
//! Exports:
//! - [`delta_has_client_content`] — does an OpenAI/Claude/Responses
//!   delta carry client-consumable output (non-empty `content`,
//!   `tool_calls`, or `output_text`)? `role`/`reasoning_content` do
//!   NOT count — see the JS comments for why.
//! - [`inspect_sse_line`] — inspect one complete client-format SSE
//!   line (`"data: {...}"` / `"data: [DONE]"` / non-data) and report
//!   `{content, finishReason}`. Handles OpenAI `choices` deltas,
//!   Claude `content_block_*`/`message_delta` events, and Responses
//!   API `response.*` events.
//! - [`SseScanState::scan`] — scan the COMPLETE lines of a decoded SSE
//!   buffer, latching `saw_content`/`finish_reason` and carrying the
//!   trailing partial line in `pending` (the JS `state.pending`).
//! - [`is_no_retry_finish`] — `"content_filter"` (any case) finishes
//!   that must not be retried.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (357 cases); `tests/unit.rs`
//! covers the domain semantics.
//!
//! Documented divergences from the JS original (`INTENTIONAL_CHANGE`
//! candidates — see docs/migration/real-crate-migration.md):
//! - **`line`/`text` are `&str`.** JS calls `.trimStart()`/`.split()`
//!   on them — non-string args throw `TypeError`s that are
//!   unrepresentable in the typed API (recorded cases skipped).
//! - **Wire markers are not honored.** `$undefined`/`$utf16`/`$map`/
//!   `$set`/`$bytes`/`$num`/`$bigint` objects are treated as ordinary
//!   JSON (an object is truthy, a `$utf16` "string" is not a string).
//!   Recorded cases containing markers are skipped.
//! - **`delta`/`parsed`/`choice` values are plain `serde_json::Value`.**
//!   The delta/event shapes are genuinely heterogeneous wire JSON, so
//!   the boundary keeps `Value` — but with plain-JSON truthiness and
//!   string semantics (no marker objects, no lone surrogates).
//! - **`finish_reason` echoes are `Value`.** `choice.finish_reason` is
//!   passed through verbatim (any JSON); the mapped event finishes are
//!   strings. [`is_no_retry_finish`] takes `Option<&str>` — JS
//!   `String(v)` coercion means a single-element array
//!   `["content_filter"]` would also match; unrepresentable.
//! - **`SseScanState` replaces the JS `state` object.** JS accepts any
//!   object/array (named-prop assignment) and throws strict-mode
//!   `TypeError`s on primitives; the typed struct has exactly the three
//!   fields the algorithm uses (`saw_content`, `finish_reason`,
//!   `pending`). Extra JS state keys are not preserved.
//! - **UTF-16 vs chars.** JS iterates strings by UTF-16 code unit; the
//!   typed API iterates `encode_utf16()` units where the original did
//!   (SSE `choices` string iteration), preserving lone-surrogate
//!   lossy behavior.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/services/emptyFailover.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is
// deleted.

use serde_json::{Map, Value, json};

/// JS `String.prototype.trim`/`trimStart` whitespace set —
/// WhiteSpace + LineTerminator (incl. U+FEFF, excl. U+0085).
const JS_WS: &[char] = &[
    ' ', '\t', '\n', '\r', '\u{0b}', '\u{0c}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}',
    '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}',
    '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c| JS_WS.contains(&c))
}

fn js_trim_start(s: &str) -> &str {
    s.trim_start_matches(|c| JS_WS.contains(&c))
}

/// Plain-JSON truthiness (`undefined` is `None`).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key)
}

/// `typeof s === "string" && s.length > 0` (UTF-16 units — any
/// non-empty `&str`-backed string has at least one).
fn non_empty_string(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::String(s)) if !s.is_empty())
}

// ---- schema constants (open-sse/translator/schema/*) -------------------------

const CLAUDE_EVENT_CONTENT_BLOCK_DELTA: &str = "content_block_delta";
const CLAUDE_EVENT_CONTENT_BLOCK_START: &str = "content_block_start";
const CLAUDE_EVENT_MESSAGE_DELTA: &str = "message_delta";
const CLAUDE_DELTA_TEXT: &str = "text_delta";
const CLAUDE_DELTA_INPUT_JSON: &str = "input_json_delta";
const CLAUDE_BLOCK_TEXT: &str = "text";
const CLAUDE_BLOCK_TOOL_USE: &str = "tool_use";

const RESPONSES_EVENT_PREFIX: &str = "response.";
const RESPONSES_OUTPUT_TEXT_DELTA: &str = "response.output_text.delta";
const RESPONSES_FUNCTION_CALL_ARGUMENTS_DELTA: &str = "response.function_call_arguments.delta";
const RESPONSES_CUSTOM_TOOL_CALL_INPUT_DELTA: &str = "response.custom_tool_call_input.delta";
const RESPONSES_OUTPUT_TEXT_DONE: &str = "response.output_text.done";
const RESPONSES_OUTPUT_ITEM_ADDED: &str = "response.output_item.added";
const RESPONSES_OUTPUT_ITEM_DONE: &str = "response.output_item.done";
const RESPONSES_COMPLETED: &str = "response.completed";
const RESPONSES_INCOMPLETE: &str = "response.incomplete";
const RESPONSES_FAILED: &str = "response.failed";

const RESPONSES_ITEM_FUNCTION_CALL: &str = "function_call";
const RESPONSES_ITEM_CUSTOM_TOOL_CALL: &str = "custom_tool_call";

const OPENAI_FINISH_STOP: &str = "stop";
const OPENAI_FINISH_LENGTH: &str = "length";
const OPENAI_FINISH_CONTENT_FILTER: &str = "content_filter";
const RESPONSES_STATUS_INCOMPLETE: &str = "incomplete";
const RESPONSES_STATUS_FAILED: &str = "failed";

/// The `{content, finishReason}` report `inspectSSELine` /
/// `inspectClaudeEvent` / `inspectResponsesEvent` produce. `finish_reason`
/// is `None` for JS `null`.
#[derive(Debug, Clone, PartialEq)]
pub struct InspectInfo {
    /// Whether the line/event carries client-consumable content.
    pub content: bool,
    /// The finish reason — a mapped string (`"stop"`, `"length"`,
    /// `"tool_calls"`, `"content_filter"`, `"incomplete"`, `"failed"`)
    /// or the verbatim `choice.finish_reason` echo.
    pub finish_reason: Option<Value>,
}

impl InspectInfo {
    fn new(content: bool, finish_reason: Option<Value>) -> Self {
        Self {
            content,
            finish_reason,
        }
    }

    /// The JS `{content, finishReason}` object (`finishReason: null`
    /// when absent).
    pub fn to_value(&self) -> Value {
        json!({
            "content": self.content,
            "finishReason": self.finish_reason.clone().unwrap_or(Value::Null),
        })
    }
}

// ---- toOpenAIFinish (claude branch only — the sole call site) -----------------

/// `toOpenAIFinish(reason, "claude")`.
fn to_openai_finish_claude(reason: &str) -> &'static str {
    match reason {
        "end_turn" | "stop_sequence" => "stop",
        "max_tokens" => "length",
        "tool_use" => "tool_calls",
        "refusal" => "content_filter",
        _ => "stop",
    }
}

// ---- deltaHasClientContent ----------------------------------------------------

/// `deltaHasClientContent(delta)` — see the JS doc comment: a chunk
/// counts only if it carries `delta.content` (non-empty string or
/// non-empty parts array), `delta.tool_calls` (non-empty), or
/// `delta.output_text` (non-empty string). `role` and reasoning fields
/// deliberately do not count.
///
/// `None` models JS `undefined`/falsy → `false`. Non-object values
/// (strings, numbers, booleans) → `false`.
pub fn delta_has_client_content(delta: Option<&Value>) -> bool {
    let Some(delta) = delta else { return false };
    // `!delta || typeof delta !== "object"` → false. Arrays count as
    // objects for the member reads (they have no matching keys).
    if !matches!(delta, Value::Object(_) | Value::Array(_)) {
        return false;
    }
    if let Some(cv) = prop(delta, "content") {
        if non_empty_string(Some(cv)) {
            return true;
        }
        if let Value::Array(a) = cv
            && !a.is_empty()
        {
            return true;
        }
    }
    if let Some(Value::Array(a)) = prop(delta, "tool_calls")
        && !a.is_empty()
    {
        return true;
    }
    non_empty_string(prop(delta, "output_text"))
}

// ---- inspectSSELine ------------------------------------------------------------

/// Non-ollama `parseSSELine` (the only branch `inspectSSELine` can
/// reach): `"data: …"` frames → parsed JSON / `{done:true}` for
/// `"[DONE]"`; anything else → `None`.
fn parse_sse_line_peek(line: &str) -> Option<Value> {
    if line.is_empty() {
        return None; // `!line` → null
    }
    let units: Vec<u16> = line.encode_utf16().collect();
    if units.first().copied() != Some(100) {
        return None; // charCodeAt(0) !== 'd'
    }
    let data = if units.len() > 5 {
        String::from_utf16_lossy(&units[5..]).to_string()
    } else {
        String::new()
    };
    let data = js_trim(&data);
    if data == "[DONE]" {
        return Some(json!({ "done": true }));
    }
    serde_json::from_str::<Value>(data).ok()
}

/// `inspectClaudeEvent` — Claude `content_block_delta` /
/// `content_block_start` / `message_delta` events.
fn inspect_claude_event(obj: &Value) -> InspectInfo {
    let mut content = false;
    let mut finish_reason = None;
    let empty = Value::Object(Map::new());
    match prop(obj, "type").and_then(Value::as_str) {
        Some(CLAUDE_EVENT_CONTENT_BLOCK_DELTA) => {
            // `const d = obj.delta || {}`
            let d = match prop(obj, "delta") {
                Some(dv) if truthy(Some(dv)) => dv,
                _ => &empty,
            };
            match prop(d, "type").and_then(Value::as_str) {
                Some(CLAUDE_DELTA_TEXT) => {
                    content = non_empty_string(prop(d, "text"));
                }
                Some(CLAUDE_DELTA_INPUT_JSON) => {
                    content = non_empty_string(prop(d, "partial_json"));
                }
                _ => {}
            }
        }
        Some(CLAUDE_EVENT_CONTENT_BLOCK_START) => {
            let b = match prop(obj, "content_block") {
                Some(bv) if truthy(Some(bv)) => bv,
                _ => &empty,
            };
            match prop(b, "type").and_then(Value::as_str) {
                Some(CLAUDE_BLOCK_TOOL_USE) => content = true,
                Some(CLAUDE_BLOCK_TEXT) => content = non_empty_string(prop(b, "text")),
                _ => {}
            }
        }
        Some(CLAUDE_EVENT_MESSAGE_DELTA) => {
            // `obj.delta?.stop_reason` — optional chain on the RAW delta.
            let stop = prop(obj, "delta")
                .filter(|d| !d.is_null())
                .and_then(|d| prop(d, "stop_reason"));
            if let Some(sr) = stop
                && truthy(Some(sr))
            {
                // `toOpenAIFinish` reads `as_js_string(reason)` — a
                // truthy NON-string stop_reason hits the `_` arm and
                // still maps to `"stop"`.
                finish_reason = Some(json!(to_openai_finish_claude(
                    sr.as_str().unwrap_or("")
                )));
            }
        }
        _ => {}
    }
    InspectInfo::new(content, finish_reason)
}

/// `inspectResponsesEvent` — Responses API `response.*` events.
fn inspect_responses_event(obj: &Value) -> InspectInfo {
    let mut content = false;
    let mut finish_reason = None;
    match prop(obj, "type").and_then(Value::as_str) {
        Some(RESPONSES_OUTPUT_TEXT_DELTA)
        | Some(RESPONSES_FUNCTION_CALL_ARGUMENTS_DELTA)
        | Some(RESPONSES_CUSTOM_TOOL_CALL_INPUT_DELTA) => {
            content = non_empty_string(prop(obj, "delta"));
        }
        Some(RESPONSES_OUTPUT_TEXT_DONE) => {
            content = non_empty_string(prop(obj, "text"));
        }
        Some(RESPONSES_OUTPUT_ITEM_ADDED) | Some(RESPONSES_OUTPUT_ITEM_DONE) => {
            // `RESPONSES_TOOL_ITEMS.has(obj.item?.type)` — SameValueZero
            // on the raw type; only exact strings match.
            let it = prop(obj, "item")
                .filter(|i| !i.is_null())
                .and_then(|i| prop(i, "type"));
            content = it
                .and_then(Value::as_str)
                .is_some_and(|s| s == RESPONSES_ITEM_FUNCTION_CALL || s == RESPONSES_ITEM_CUSTOM_TOOL_CALL);
        }
        Some(RESPONSES_COMPLETED) => {
            finish_reason = Some(json!(OPENAI_FINISH_STOP));
        }
        Some(RESPONSES_INCOMPLETE) => {
            let reason = prop(obj, "response")
                .filter(|r| !r.is_null())
                .and_then(|r| prop(r, "incomplete_details"))
                .filter(|d| !d.is_null())
                .and_then(|d| prop(d, "reason"));
            finish_reason = Some(match reason.and_then(Value::as_str) {
                Some("max_output_tokens") => json!(OPENAI_FINISH_LENGTH),
                Some("content_filter") => json!(OPENAI_FINISH_CONTENT_FILTER),
                _ => json!(RESPONSES_STATUS_INCOMPLETE),
            });
        }
        Some(RESPONSES_FAILED) => {
            finish_reason = Some(json!(RESPONSES_STATUS_FAILED));
        }
        _ => {}
    }
    InspectInfo::new(content, finish_reason)
}

/// `inspectSSELine(line)` — inspect one complete client-format SSE
/// line. `line` is the raw line (`"data: {...}"`, `"data: [DONE]"`,
/// comments, empty). Non-data lines and `[DONE]` report
/// `{content:false, finishReason:null}`.
///
/// `Err` reproduces the JS `TypeError` for a truthy non-iterable
/// `parsed.choices` member (`"… is not iterable (cannot read property
/// Symbol(Symbol.iterator))"`).
pub fn inspect_sse_line(line: &str) -> Result<InspectInfo, String> {
    let trimmed = js_trim_start(line);
    let Some(parsed) = parse_sse_line_peek(trimmed) else {
        return Ok(InspectInfo::new(false, None));
    };
    // `!parsed || parsed.done`
    if !truthy(Some(&parsed)) || truthy(prop(&parsed, "done")) {
        return Ok(InspectInfo::new(false, None));
    }
    // `typeof parsed.type === "string" && !Array.isArray(parsed.choices)`
    let is_string_type = prop(&parsed, "type").is_some_and(Value::is_string);
    let choices_is_array = matches!(prop(&parsed, "choices"), Some(Value::Array(_)));
    if is_string_type && !choices_is_array {
        let t = prop(&parsed, "type").and_then(Value::as_str).unwrap_or("");
        return Ok(if t.starts_with(RESPONSES_EVENT_PREFIX) {
            inspect_responses_event(&parsed)
        } else {
            inspect_claude_event(&parsed)
        });
    }
    // `for (const choice of parsed.choices || [])` — JS iterates:
    // strings → UTF-16 units, arrays → elements; other truthy values
    // throw the V8 not-iterable TypeError.
    let iter: Vec<Value> = match prop(&parsed, "choices") {
        Some(Value::String(s)) if !s.is_empty() => s
            .encode_utf16()
            .map(|u| Value::String(String::from_utf16_lossy(&[u])))
            .collect(),
        Some(Value::Array(a)) => a.clone(),
        Some(v) if truthy(Some(v)) => {
            let desc = match v {
                Value::Number(n) => format!(
                    "number {}",
                    js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
                ),
                Value::Bool(b) => format!("boolean {b}"),
                Value::Object(_) => "object".to_string(),
                _ => "value".to_string(),
            };
            return Err(format!(
                "TypeError: {desc} is not iterable (cannot read property Symbol(Symbol.iterator))"
            ));
        }
        _ => Vec::new(),
    };
    let mut content = false;
    let mut finish_reason = None;
    for choice in &iter {
        // `choice.delta || choice.message || {}` — null choice throws.
        if choice.is_null() {
            return Err("TypeError: Cannot read properties of null (reading 'delta')".into());
        }
        let d = prop(choice, "delta");
        let m = prop(choice, "message");
        let picked = match (d, m) {
            (Some(x), _) if truthy(Some(x)) => x,
            (_, Some(x)) if truthy(Some(x)) => x,
            _ => &Value::Object(Map::new()),
        };
        if delta_has_client_content(Some(picked)) {
            content = true;
        }
        if let Some(fr) = prop(choice, "finish_reason")
            && truthy(Some(fr))
        {
            finish_reason = Some(fr.clone());
        }
    }
    Ok(InspectInfo::new(content, finish_reason))
}

// ---- scanSSEBuffer ---------------------------------------------------------------

/// The running decision state for [`SseScanState::scan`] — the typed
/// replacement for the JS `state` object (`{sawContent, finishReason,
/// pending}`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SseScanState {
    /// Latched once any scanned line carried content.
    pub saw_content: bool,
    /// The first buffer's LAST truthy `finishReason` wins per scan;
    /// `None` models JS `null`/absent.
    pub finish_reason: Option<Value>,
    /// The trailing partial line — prepend it to the next chunk's
    /// text before scanning again (JS `state.pending`).
    pub pending: String,
}

impl SseScanState {
    /// `{sawContent: false, finishReason: null}` — the JS default.
    pub fn new() -> Self {
        Self::default()
    }

    /// `scanSSEBuffer(text, state)` — scan the COMPLETE lines of a
    /// decoded SSE buffer (split on `'\n'`; the last fragment is not
    /// yet a complete line). Updates `pending`, latches
    /// `saw_content`, and records the last truthy `finish_reason` of
    /// this buffer. On `Err` the state is left untouched (the JS
    /// edits are only applied after the whole scan succeeds).
    pub fn scan(&mut self, text: &str) -> Result<(), String> {
        // `text.split("\n")` keeps '\r'; last element is the pending
        // fragment.
        let mut parts: Vec<&str> = text.split('\n').collect();
        let pending = parts.pop().unwrap_or("").to_string();

        let mut any_content = false;
        let mut last_finish: Option<Value> = None;
        for line in &parts {
            let r = inspect_sse_line(line)?;
            if r.content {
                any_content = true;
            }
            if let Some(fr) = r.finish_reason
                && truthy(Some(&fr))
            {
                last_finish = Some(fr);
            }
        }

        // JS assignment order: `pending` first, then sawContent /
        // finishReason — net effect on the typed state is identical.
        self.pending = pending;
        if any_content {
            self.saw_content = true;
        }
        if let Some(fr) = last_finish {
            self.finish_reason = Some(fr);
        }
        Ok(())
    }
}

// ---- isNoRetryFinish -------------------------------------------------------------

/// `isNoRetryFinish(finishReason)` — true only for `"content_filter"`
/// (JS `String(v).toLowerCase()` comparison, so any letter case
/// matches). Falsy/absent → `false`; non-string JS values can never
/// produce the match (except the `["content_filter"]` array-join edge
/// — documented divergence).
pub fn is_no_retry_finish(finish_reason: Option<&str>) -> bool {
    match finish_reason {
        None => false,
        Some(s) => s.to_lowercase() == OPENAI_FINISH_CONTENT_FILTER,
    }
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
