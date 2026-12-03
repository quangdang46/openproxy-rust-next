//! The Rust port of `open-sse/handlers/chatCore/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `translateNonStreamingResponse` (`open-sse/handlers/chatCore/nonStreamingHandler.js:97`).
pub fn translate_non_streaming_response(
    response_body: serde_json::Value,
    target_format: serde_json::Value,
    source_format: serde_json::Value,
    custom_tool_names: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (
        &response_body,
        &target_format,
        &source_format,
        &custom_tool_names,
    );
    unimplemented!(
        "port `translateNonStreamingResponse` from open-sse/handlers/chatCore/nonStreamingHandler.js"
    )
}

/// Port of `extractRequestConfig` (`open-sse/handlers/chatCore/requestDetail.js:16`).
pub fn extract_request_config(
    body: serde_json::Value,
    stream: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&body, &stream);
    unimplemented!("port `extractRequestConfig` from open-sse/handlers/chatCore/requestDetail.js")
}

/// Port of `extractUsageFromResponse` (`open-sse/handlers/chatCore/requestDetail.js:24`).
pub fn extract_usage_from_response(
    response_body: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &response_body;
    unimplemented!(
        "port `extractUsageFromResponse` from open-sse/handlers/chatCore/requestDetail.js"
    )
}

/// Port of `buildRequestDetail` (`open-sse/handlers/chatCore/requestDetail.js:82`).
pub fn build_request_detail(
    base: serde_json::Value,
    overrides: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&base, &overrides);
    unimplemented!("port `buildRequestDetail` from open-sse/handlers/chatCore/requestDetail.js")
}

/// Port of `formatDoneLine` (`open-sse/handlers/chatCore/requestDetail.js:101`).
pub fn format_done_line(arg0: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &arg0;
    unimplemented!("port `formatDoneLine` from open-sse/handlers/chatCore/requestDetail.js")
}

/// Port of `saveUsageStats` (`open-sse/handlers/chatCore/requestDetail.js:118`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub fn save_usage_stats(arg0: serde_json::Value, stdout: &mut String) -> Result<(), String> {
    let _ = (&arg0, &stdout);
    unimplemented!("port `saveUsageStats` from open-sse/handlers/chatCore/requestDetail.js")
}

/// Port of `parseSSEToOpenAIResponse` (`open-sse/handlers/chatCore/sseToJsonHandler.js:115`).
pub fn parse_sse_to_open_ai_response(
    raw_sse: serde_json::Value,
    fallback_model: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&raw_sse, &fallback_model);
    unimplemented!(
        "port `parseSSEToOpenAIResponse` from open-sse/handlers/chatCore/sseToJsonHandler.js"
    )
}
