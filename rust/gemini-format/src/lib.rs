//! Gemini format helpers — real-Rust port, migrated off the
//! rust-anything JS-semantics scaffold. Typed API delegates to the
//! graduated `port::` implementation; `src/wire.rs` + `src/napi.rs`
//! stay behind the non-default `napi-compat` feature. `js-bridge`
//! is a plain dependency (`port.rs` uses `crate::js` helpers).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! 368-case corpus (44 recorded JS throws); `tests/unit.rs` pins
//! corpus-derived expectations.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `convertOpenAIContentToParts(content)`.
pub fn convert_open_ai_content_to_parts(content: &Value) -> Result<Value, String> {
    port::convert_open_ai_content_to_parts(content.clone())
}

/// `extractTextContent(content, separator?)`.
pub fn extract_text_content(content: &Value, separator: Option<String>) -> Result<Value, String> {
    port::extract_text_content(content.clone(), separator)
}

/// `tryParseJSON(str)`.
pub fn try_parse_json(s: &Value) -> Result<Value, String> {
    port::try_parse_json(s.clone())
}

/// `cleanJSONSchemaForAntigravity(schema)`.
pub fn clean_json_schema_for_antigravity(schema: &Value) -> Result<Value, String> {
    port::clean_json_schema_for_antigravity(schema.clone())
}

/// `sanitizeFunctionResponsePayload(value)`.
pub fn sanitize_function_response_payload(value: &Value) -> Result<Value, String> {
    port::sanitize_function_response_payload(value.clone())
}

/// `normalizeGeminiContents(contents, model?)`.
pub fn normalize_gemini_contents(contents: &Value, model: Option<&Value>) -> Result<Value, String> {
    port::normalize_gemini_contents(contents.clone(), model.cloned())
}
