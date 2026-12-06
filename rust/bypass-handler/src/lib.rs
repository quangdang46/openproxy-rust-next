//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `handleBypassRequest` decision core (`bypassHandler.js:11`):
/// `Some(true)` = naming bypass, `Some(false)` = plain bypass.
pub fn should_bypass(body: &Value, user_agent: &str, cc_filter_naming: bool, skip_patterns: &[String]) -> Option<bool> {
    port::should_bypass(body, user_agent, cc_filter_naming, skip_patterns)
}

/// `getText(content)` (`bypassHandler.js:16`).
pub fn get_text(content: Option<&Value>) -> String {
    port::get_text(content)
}

/// `createOpenAIResponse(model, text)` (`bypassHandler.js:105`).
pub fn openai_response(model: &str, text: &str, id: &str, created: i64) -> Value {
    port::openai_response(model, text, id, created)
}

/// `createOpenAIStreamingChunks` (`bypassHandler.js:277`).
pub fn openai_streaming_chunks(complete: &Value) -> Value {
    port::openai_streaming_chunks(complete)
}

/// `mergeChunksToResponse` (`bypassHandler.js:219`).
pub fn merge_chunks_to_response(chunks: &[Value], is_claude_format: bool, fallback: &Value) -> Value {
    port::merge_chunks_to_response(chunks, is_claude_format, fallback)
}

/// Naming-bypass title (`bypassHandler.js:94`).
pub fn naming_title(body: &Value) -> String {
    port::naming_title(body)
}
