//! Perplexity Web executor helpers — real-Rust port of 9router `open-sse/executors/perplexity-web.js`.
//!
//! Migrated off the rust-anything JS-semantics scaffold onto the typed
//! v0.2.0 API pattern: `src/{js,utf16,port}.rs` are pure Rust
//! (`serde_json` domain) and graduated to the implementation — the
//! typed functions below delegate to `port::` directly.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API /
//! binary-wire transition glue, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.
//!
//! Boundary convention: request/response payloads are
//! `&serde_json::Value` because the JS originals accept arbitrary
//! parsed JSON and apply full JS coercion (`?.`, truthiness,
//! `String()`, `Number()`). Wire-marker objects
//! (`{"$undefined":…}`, `{"$num":…}`, `{"$utf16":…}`,
//! `{"$bytes":…}`, …) are honored by the port exactly like plain
//! JSON — recorded marker cases replay through the same boundary.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus through the typed API;
//! `tests/unit.rs` covers the domain rules.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust and ARE the implementation.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API /
//! binary-wire transition glue behind `napi-compat`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;


/// Extract a JS string result. The port returns `Value::String` for
/// every recorded case; a wire marker (e.g. `$utf16` lone surrogates,
/// unrepresentable in `String`) or any other shape is surfaced as an
/// error rather than silently corrupted.
fn string_result(out: Value, f: &str) -> Result<String, String> {
    match out {
        Value::String(s) => Ok(s),
        other => Err(format!("{f}: unrepresentable result {other}")),
    }
}

/// Extract a JS boolean result (predicate-style ports always produce
/// `Value::Bool`).
fn bool_result(out: Value, f: &str) -> Result<bool, String> {
    match out {
        Value::Bool(b) => Ok(b),
        other => Err(format!("{f}: unrepresentable result {other}")),
    }
}


/// `sessionKey(history)` → the deterministic session key string.
///
/// Port of `sessionKey` (`open-sse/executors/perplexity-web.js`).
pub fn session_key(history: &Value) -> Result<String, String> {
    string_result(port::session_key(history.clone())?, "session_key")
}

/// `parseOpenAIMessages(messages)` → `{systemMsg, history,
/// currentMsg}`.
///
/// Port of `parseOpenAIMessages` (`open-sse/executors/perplexity-web.js`).
pub fn parse_open_ai_messages(messages: &Value) -> Result<Value, String> {
    port::parse_open_ai_messages(messages.clone())
}

/// `formatToolsHint(tools)` → the tools hint string.
///
/// Port of `formatToolsHint` (`open-sse/executors/perplexity-web.js`).
pub fn format_tools_hint(tools: &Value) -> Result<String, String> {
    string_result(port::format_tools_hint(tools.clone())?, "format_tools_hint")
}

/// `buildQuery(parsed, followUpUuid, tools)` → the assembled query
/// object.
///
/// Port of `buildQuery` (`open-sse/executors/perplexity-web.js`).
pub fn build_query(
    parsed: &Value,
    follow_up_uuid: &Value,
    tools: &Value,
) -> Result<Value, String> {
    port::build_query(parsed.clone(), follow_up_uuid.clone(), tools.clone())
}
