//! The Rust port of `open-sse/executors/perplexity-web.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `parseOpenAIMessages` (`open-sse/executors/perplexity-web.js:138`).
pub fn parse_open_ai_messages(messages: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &messages;
    unimplemented!("port `parseOpenAIMessages` from open-sse/executors/perplexity-web.js")
}

/// Port of `buildQuery` (`open-sse/executors/perplexity-web.js:195`).
pub fn build_query(
    parsed: serde_json::Value,
    follow_up_uuid: serde_json::Value,
    tools: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&parsed, &follow_up_uuid, &tools);
    unimplemented!("port `buildQuery` from open-sse/executors/perplexity-web.js")
}

/// Port of `buildPplxRequestBody` (`open-sse/executors/perplexity-web.js:160`).
pub fn build_pplx_request_body(
    query: serde_json::Value,
    mode: serde_json::Value,
    model_pref: serde_json::Value,
    follow_up_uuid: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&query, &mode, &model_pref, &follow_up_uuid);
    unimplemented!("port `buildPplxRequestBody` from open-sse/executors/perplexity-web.js")
}

/// Port of `formatToolsHint` (`open-sse/executors/perplexity-web.js:184`).
pub fn format_tools_hint(tools: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &tools;
    unimplemented!("port `formatToolsHint` from open-sse/executors/perplexity-web.js")
}

/// Port of `sessionKey` (`open-sse/executors/perplexity-web.js:40`).
pub fn session_key(history: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &history;
    unimplemented!("port `sessionKey` from open-sse/executors/perplexity-web.js")
}
