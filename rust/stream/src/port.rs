//! The Rust port of `open-sse/utils/stream.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `createSSEStream` (`open-sse/utils/stream.js:47`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub fn create_sse_stream(
    options: Option<serde_json::Value>,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&options, &stdout);
    Err("js_only: createSSEStream — SSE TransformStream/Response construction — streams cannot cross the bridge; stays JS".into())
}

/// Port of `createSSETransformStreamWithLogger` (`open-sse/utils/stream.js:593`).
pub fn create_sse_transform_stream_with_logger(
    target_format: serde_json::Value,
    source_format: serde_json::Value,
    provider: Option<serde_json::Value>,
    req_logger: Option<serde_json::Value>,
    tool_name_map: Option<serde_json::Value>,
    model: Option<serde_json::Value>,
    connection_id: Option<serde_json::Value>,
    body: Option<serde_json::Value>,
    on_stream_complete: Option<serde_json::Value>,
    api_key: Option<serde_json::Value>,
    custom_tool_names: Option<serde_json::Value>,
    credentials: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (
        &target_format,
        &source_format,
        &provider,
        &req_logger,
        &tool_name_map,
        &model,
        &connection_id,
        &body,
        &on_stream_complete,
        &api_key,
        &custom_tool_names,
        &credentials,
    );
    Err("js_only: createSSETransformStreamWithLogger — SSE TransformStream + request-logger closure — streams/callbacks cannot cross; stays JS".into())
}

/// Port of `createPassthroughStreamWithLogger` (`open-sse/utils/stream.js:611`).
pub fn create_passthrough_stream_with_logger(
    provider: Option<serde_json::Value>,
    req_logger: Option<serde_json::Value>,
    model: Option<serde_json::Value>,
    connection_id: Option<serde_json::Value>,
    body: Option<serde_json::Value>,
    on_stream_complete: Option<serde_json::Value>,
    api_key: Option<serde_json::Value>,
    tool_name_map: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (
        &provider,
        &req_logger,
        &model,
        &connection_id,
        &body,
        &on_stream_complete,
        &api_key,
        &tool_name_map,
    );
    Err("js_only: createPassthroughStreamWithLogger — SSE TransformStream + request-logger closure — streams/callbacks cannot cross; stays JS".into())
}
