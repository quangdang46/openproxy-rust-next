//! OpenAI Responses-API stream event helpers.
//!
//! Real-Rust port of the two pure exports of 9router
//! `open-sse/utils/responsesStreamHelpers.js`
//! (`getOpenAIResponsesEventName`, `isOpenAIResponsesTerminalEvent`),
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: the JS wrapper at
//! `js/9router/open-sse/utils/responsesStreamHelpers.js`.
//!
//! Semantics of [`openai_responses_event_name`]:
//! 1. `event_name` truthy → returned unchanged (the JS original echoes
//!    whatever it was given, so the typed API returns `Value`).
//! 2. Otherwise, when `chunk` is truthy and `chunk.type` is a string →
//!    that string.
//! 3. Otherwise → `None` (JS `null`).
//!
//! [`is_openai_responses_terminal_event`] resolves the event name the same
//! way, then reports `true` when the name is one of
//! `response.completed`, `response.done`, `response.failed` or `error`,
//! **or** when `chunk.response.status` is `"completed"`/`"failed"`.
//!
//! `serde_json::Value` is kept in the signatures deliberately: the event
//! name position genuinely carries arbitrary JSON in the recorded corpus
//! (arrays, objects, booleans are echoed back), and `chunk` is an
//! arbitrary event object — this is the passthrough-translator exception
//! of plan §2.3, not lazy typing. The JS-semantics engine is gone from
//! the default build.
//!
//! The other two JS exports (`buildAbortedResponsesTerminalBytes`,
//! `formatIncompleteOpenAIResponsesStreamFailure`) stay JS-only: they need
//! `TextEncoder`, `Date.now` and `formatSSE`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (178 cases) through both functions.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON truthiness.** `null`/`false`/`0`/`""` are falsy;
//!   arrays, objects and non-empty strings are truthy. Wire-marker
//!   objects (`{"$undefined":true}`, `{"$num":"0"}`, …) are a `napi-compat`
//!   encoding artifact — inside the real API they are ordinary objects.
//! - **`chunk.type`/`status` access.** Only plain JSON objects are
//!   inspected; JS optional-chaining on primitives also yields
//!   `undefined`, so behavior matches for all JSON inputs.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` /
//! `js/9router/open-sse/utils/responsesStreamHelpers.js` keep working
//! during the JS→Rust transition. The scaffold is slated for deletion —
//! see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition module
// (src/napi.rs) retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::Value;

/// Event names that terminate an OpenAI Responses stream — the same set
/// as the JS original.
const TERMINAL_EVENT_NAMES: [&str; 4] = [
    "response.completed",
    "response.done",
    "response.failed",
    "error",
];

/// JS truthiness over plain JSON values (no marker decoding — see crate
/// docs). `NaN` cannot occur in `serde_json::Value`.
fn json_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Resolve the effective event name for a stream chunk.
///
/// Port of `getOpenAIResponsesEventName`
/// (`open-sse/utils/responsesStreamHelpers.js`). `Some` carries either the
/// truthy `event_name` verbatim or `chunk.type` when it is a string;
/// `None` is the JS `null` result.
pub fn openai_responses_event_name(event_name: &Value, chunk: &Value) -> Option<Value> {
    if json_truthy(event_name) {
        return Some(event_name.clone());
    }
    // `chunk && typeof chunk.type === "string"` — `Value::get` already
    // yields `None` for non-objects, matching JS `?.`/boxing semantics.
    if json_truthy(chunk)
        && let Some(t) = chunk.get("type").and_then(Value::as_str)
    {
        return Some(Value::String(t.to_string()));
    }
    None
}

/// Whether the chunk/event pair terminates an OpenAI Responses stream.
///
/// Port of `isOpenAIResponsesTerminalEvent`
/// (`open-sse/utils/responsesStreamHelpers.js`). True when the resolved
/// event name is a terminal name, or when `chunk.response.status` is
/// `"completed"`/`"failed"`.
pub fn is_openai_responses_terminal_event(event_name: &Value, chunk: &Value) -> bool {
    let name = openai_responses_event_name(event_name, chunk);
    if name
        .as_ref()
        .and_then(Value::as_str)
        .is_some_and(|s| TERMINAL_EVENT_NAMES.contains(&s))
    {
        return true;
    }
    // `chunk?.response?.status` — primitives yield undefined → no match.
    let status = chunk
        .get("response")
        .and_then(|r| r.get("status"))
        .and_then(Value::as_str);
    matches!(status, Some("completed") | Some("failed"))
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
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
