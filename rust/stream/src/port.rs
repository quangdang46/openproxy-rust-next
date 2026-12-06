//! Pure cores ported from `open-sse/utils/stream.js` +
//! `open-sse/utils/sseConstants.js` +
//! `open-sse/config/runtimeConfig.js` (SSE header sets, `[DONE]`
//! frame, stream-mode + timeout constants); the transform-stream
//! factories (translator/usage IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `SSE_DONE` (`sseConstants.js:2`).
pub const SSE_DONE: &str = "data: [DONE]\n\n";
/// `PENDING_COMPLETION_FLUSH_MS` (`stream.js:31`).
pub const PENDING_COMPLETION_FLUSH_MS: i64 = 3000;
/// `STREAM_STALL_TIMEOUT_MS` default (`runtimeConfig.js:55`).
pub const STREAM_STALL_TIMEOUT_MS: i64 = 360 * 1000;
/// `STREAM_FIRST_CHUNK_TIMEOUT_MS` default (`runtimeConfig.js:58`).
pub const STREAM_FIRST_CHUNK_TIMEOUT_MS: i64 = 200 * 1000;

/// `STREAM_MODE` (`stream.js:23-26`).
pub const STREAM_MODE_TRANSLATE: &str = "translate";
pub const STREAM_MODE_PASSTHROUGH: &str = "passthrough";

/// `SSE_HEADERS` (`sseConstants.js:4-8`).
pub fn sse_headers() -> Value {
    json!({"Content-Type": "text/event-stream", "Cache-Control": "no-cache", "Connection": "keep-alive"})
}

/// `SSE_HEADERS_NO_BUFFER` (`sseConstants.js:11-15`).
pub fn sse_headers_no_buffer() -> Value {
    json!({"Content-Type": "text/event-stream", "Cache-Control": "no-cache", "X-Accel-Buffering": "no"})
}

/// `SSE_HEADERS_CORS` (`sseConstants.js:18-23`).
pub fn sse_headers_cors() -> Value {
    json!({"Content-Type": "text/event-stream", "Cache-Control": "no-cache", "Connection": "keep-alive", "Access-Control-Allow-Origin": "*"})
}

/// `createSSEStream` — translator/usage IO; stays JS.
pub fn create_sse_stream(options: Value) -> Result<Value, String> {
    let _ = &options;
    Err("js_only: createSSEStream stays in JS (stream IO)".to_string())
}

/// `createSSETransformStreamWithLogger` — IO; stays JS.
pub fn create_sse_transform_stream_with_logger(options: Value) -> Result<Value, String> {
    let _ = &options;
    Err("js_only: createSSETransformStreamWithLogger stays in JS (stream IO)".to_string())
}

/// `createPassthroughStreamWithLogger` — IO; stays JS.
pub fn create_passthrough_stream_with_logger(options: Value) -> Result<Value, String> {
    let _ = &options;
    Err("js_only: createPassthroughStreamWithLogger stays in JS (stream IO)".to_string())
}
