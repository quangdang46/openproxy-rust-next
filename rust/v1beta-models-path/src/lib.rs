//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `GEMINI_NATIVE_MODEL_PATTERN` (`route.js:17`).
pub fn is_valid_native_model(model_id: &str) -> bool {
    port::is_valid_native_model(model_id)
}

/// Resolves `{ provider, model, action }` from the path (`route.js:64-84`).
pub fn parse_path(path: &[String]) -> (String, String, bool) {
    port::parse_path(path)
}

/// `normalizeGeminiNativeModel` (`route.js:138-142`).
pub fn normalize_native_model(model: &str) -> String {
    port::normalize_native_model(model)
}

/// `FINISH_REASON_MAP` (`route.js:413-418`).
pub fn finish_reason(finish: Option<&str>) -> &'static str {
    port::finish_reason(finish)
}

/// The `{ text, thought? }` parts list (`route.js:557-561`).
pub fn message_parts(message: &Value, content_key: &str) -> Vec<Value> {
    port::message_parts(message, content_key)
}

/// `convertOpenAIResponseToGemini` shaping (`route.js:565-586`).
pub fn gemini_response(body: &Value, model: &str) -> Value {
    port::gemini_response(body, model)
}
