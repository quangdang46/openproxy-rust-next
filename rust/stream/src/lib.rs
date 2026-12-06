// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `SSE_DONE` (`sseConstants.js:2`).
pub const SSE_DONE: &str = port::SSE_DONE;
/// Pending-completion flush (`stream.js:31`).
pub const PENDING_COMPLETION_FLUSH_MS: i64 = port::PENDING_COMPLETION_FLUSH_MS;
/// Stall timeout default (`runtimeConfig.js:55`).
pub const STREAM_STALL_TIMEOUT_MS: i64 = port::STREAM_STALL_TIMEOUT_MS;
/// First-chunk timeout default (`runtimeConfig.js:58`).
pub const STREAM_FIRST_CHUNK_TIMEOUT_MS: i64 = port::STREAM_FIRST_CHUNK_TIMEOUT_MS;
/// Stream modes (`stream.js:23`).
pub const STREAM_MODE_TRANSLATE: &str = port::STREAM_MODE_TRANSLATE;
pub const STREAM_MODE_PASSTHROUGH: &str = port::STREAM_MODE_PASSTHROUGH;
/// `SSE_HEADERS` (`sseConstants.js:4`).
pub fn sse_headers() -> Value { port::sse_headers() }
/// `SSE_HEADERS_NO_BUFFER` (`sseConstants.js:11`).
pub fn sse_headers_no_buffer() -> Value { port::sse_headers_no_buffer() }
/// `SSE_HEADERS_CORS` (`sseConstants.js:18`).
pub fn sse_headers_cors() -> Value { port::sse_headers_cors() }
