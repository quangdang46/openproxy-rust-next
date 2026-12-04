//! OpenAI → Claude request translator — real-Rust port of 9router `open-sse/translator/request/openai-to-claude.js`.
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


/// Port of `openaiToClaudeRequest` (`open-sse/translator/request/openai-to-claude.js`).
///
/// `Err` carries the JS error message.
pub fn openai_to_claude_request(
    model: &Value,
    body: &Value,
    stream: &Value,
    env: &Value,
) -> Result<Value, String> {
    port::openai_to_claude_request(model.clone(), body.clone(), stream.clone(), env.clone())
}

/// Port of `openaiToClaudeRequestForAntigravity` (`open-sse/translator/request/openai-to-claude.js`).
///
/// `Err` carries the JS error message.
pub fn openai_to_claude_request_for_antigravity(
    model: &Value,
    body: &Value,
    stream: &Value,
    env: &Value,
) -> Result<Value, String> {
    port::openai_to_claude_request_for_antigravity(model.clone(), body.clone(), stream.clone(), env.clone())
}
