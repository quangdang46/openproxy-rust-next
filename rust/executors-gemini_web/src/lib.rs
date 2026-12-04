//! Gemini Web executor prompt builders — real-Rust port of 9router `open-sse/executors/gemini-web.js`.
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


/// `buildGeminiPrompt(messages)` → the assembled prompt string.
///
/// Port of `buildGeminiPrompt` (`open-sse/executors/gemini-web.js`).
pub fn build_gemini_prompt(messages: &Value) -> Result<String, String> {
    string_result(port::build_gemini_prompt(messages.clone())?, "build_gemini_prompt")
}

/// `buildGeminiToolPrompt(effectiveMessages)` → the tool prompt
/// string.
///
/// Port of `buildGeminiToolPrompt` (`open-sse/executors/gemini-web.js`).
pub fn build_gemini_tool_prompt(effective_messages: &Value) -> Result<String, String> {
    string_result(
        port::build_gemini_tool_prompt(effective_messages.clone())?,
        "build_gemini_tool_prompt",
    )
}
