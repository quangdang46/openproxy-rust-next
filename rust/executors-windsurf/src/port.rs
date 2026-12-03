//! The Rust port of `open-sse/executors/windsurf.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `resolveWsModelId` (`open-sse/executors/windsurf.js:121`).
pub fn resolve_ws_model_id(model: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &model;
    unimplemented!("port `resolveWsModelId` from open-sse/executors/windsurf.js")
}

/// Port of `buildGetChatMessageRequest` (`open-sse/executors/windsurf.js:190`).
pub fn build_get_chat_message_request(
    api_key: serde_json::Value,
    model: serde_json::Value,
    messages: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&api_key, &model, &messages);
    unimplemented!("port `buildGetChatMessageRequest` from open-sse/executors/windsurf.js")
}

/// Port of `grpcWebFrame` (`open-sse/executors/windsurf.js:209`).
pub fn grpc_web_frame(payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &payload;
    unimplemented!("port `grpcWebFrame` from open-sse/executors/windsurf.js")
}

/// Port of `decodeCompletionChunk` (`open-sse/executors/windsurf.js:311`).
pub fn decode_completion_chunk(buf: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &buf;
    unimplemented!("port `decodeCompletionChunk` from open-sse/executors/windsurf.js")
}
