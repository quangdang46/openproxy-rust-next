//! The Rust port of `open-sse/executors/cursor.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `isAgentCapableRequest` (`open-sse/executors/cursor.js:81`).
pub fn is_agent_capable_request(body: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &body;
    unimplemented!("port `isAgentCapableRequest` from open-sse/executors/cursor.js")
}

/// Port of `buildAgentRunFrame` (`open-sse/executors/cursor.js:114`).
pub fn build_agent_run_frame(
    messages: serde_json::Value,
    model: serde_json::Value,
    tools: Option<serde_json::Value>,
    reasoning_effort: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&messages, &model, &tools, &reasoning_effort);
    unimplemented!("port `buildAgentRunFrame` from open-sse/executors/cursor.js")
}

/// Port of `encodeKvClientMessage` (`open-sse/executors/cursor.js:242`).
pub fn encode_kv_client_message(
    kv_id: serde_json::Value,
    result_field: serde_json::Value,
    result_payload: serde_json::Value,
    metadata: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&kv_id, &result_field, &result_payload, &metadata);
    unimplemented!("port `encodeKvClientMessage` from open-sse/executors/cursor.js")
}

/// Port of `tailOnlyCursorMessages` (`open-sse/executors/cursor.js:399`).
pub fn tail_only_cursor_messages(messages: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &messages;
    unimplemented!("port `tailOnlyCursorMessages` from open-sse/executors/cursor.js")
}
