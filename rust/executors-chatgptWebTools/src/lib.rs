//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `sseChunk(data)` (`chatgptWebTools.js:23`).
pub fn sse_chunk(data: &Value) -> String {
    port::sse_chunk(data)
}

/// `toolCompletionToSseStream` chunk texts (`chatgptWebTools.js:54`).
pub fn tool_completion_sse_chunks(completion: &Value, cid: &str, created: &Value, model: &str) -> Vec<String> {
    port::tool_completion_sse_chunks(completion, cid, created, model)
}

/// JSON rewrite of `applyToolCallsToJsonResponse` (`chatgptWebTools.js:32`).
pub fn apply_tool_calls_to_json(body_text: &str, parsed_result: &Value) -> String {
    port::apply_tool_calls_to_json(body_text, parsed_result)
}
