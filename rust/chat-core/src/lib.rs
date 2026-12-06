//! Chat core handler helpers — real-Rust port, migrated off the rust-anything
//! JS-semantics scaffold. Typed API delegates to the graduated
//! `port::` implementation; `src/wire.rs` + `src/napi.rs` stay
//! behind the non-default `napi-compat` feature. `js-bridge` is a
//! plain dependency (`port.rs` uses `crate::js` helpers).
//! `saveUsageStats` writes to a stdout sink and has no recorded
//! corpus rows; it stays available via `port::`/`napi-compat`.

//! Recorded-case verification: `tests/recorded.rs` replays
//! `cases.jsonl`; `tests/unit.rs` pins corpus-derived expectations.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `extractRequestConfig(body, stream)`.
pub fn extract_request_config(body: &Value, stream: &Value) -> Result<Value, String> {
    port::extract_request_config(body.clone(), stream.clone())
}

/// `extractUsageFromResponse(responseBody)`.
pub fn extract_usage_from_response(response_body: &Value) -> Result<Value, String> {
    port::extract_usage_from_response(response_body.clone())
}

/// `buildRequestDetail(base, overrides?)`.
pub fn build_request_detail(base: &Value, overrides: Option<&Value>) -> Result<Value, String> {
    port::build_request_detail(base.clone(), overrides.cloned())
}

/// `formatDoneLine(arg0)`.
pub fn format_done_line(arg0: &Value) -> Result<Value, String> {
    port::format_done_line(arg0.clone())
}

/// `parseSSEToOpenAIResponse(rawSse, fallbackModel)`.
pub fn parse_sse_to_open_ai_response(raw_sse: &Value, fallback_model: &Value) -> Result<Value, String> {
    port::parse_sse_to_open_ai_response(raw_sse.clone(), fallback_model.clone())
}

/// `translateNonStreamingResponse(responseBody, targetFormat, sourceFormat, customToolNames?)`.
pub fn translate_non_streaming_response(response_body: &Value, target_format: &Value, source_format: &Value, custom_tool_names: Option<&Value>) -> Result<Value, String> {
    port::translate_non_streaming_response(response_body.clone(), target_format.clone(), source_format.clone(), custom_tool_names.cloned())
}
