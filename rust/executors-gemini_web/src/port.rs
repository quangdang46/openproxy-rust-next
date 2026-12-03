//! The Rust port of `open-sse/executors/gemini-web.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `buildGeminiPrompt` (`open-sse/executors/gemini-web.js:103`).
pub fn build_gemini_prompt(messages: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &messages;
    unimplemented!("port `buildGeminiPrompt` from open-sse/executors/gemini-web.js")
}

/// Port of `buildGeminiToolPrompt` (`open-sse/executors/gemini-web.js:160`).
pub fn build_gemini_tool_prompt(
    effective_messages: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &effective_messages;
    unimplemented!("port `buildGeminiToolPrompt` from open-sse/executors/gemini-web.js")
}

/// Port of `buildGeminiToolResponse` (`open-sse/executors/gemini-web.js:206`).
pub async fn build_gemini_tool_response(
    response_text: serde_json::Value,
    requested_tools: serde_json::Value,
    stream: serde_json::Value,
    model: serde_json::Value,
    cid: serde_json::Value,
    created: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (
        &response_text,
        &requested_tools,
        &stream,
        &model,
        &cid,
        &created,
    );
    unimplemented!("port `buildGeminiToolResponse` from open-sse/executors/gemini-web.js")
}
