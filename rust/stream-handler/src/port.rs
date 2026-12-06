//! Pure cores ported from
//! `open-sse/utils/streamHandler.js` (stall-timeout constant +
//! stream-status line shaping); controllers, timers and abort
//! plumbing stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `STREAM_STALL_TIMEOUT_MS` default (`runtimeConfig.js:55`,
/// env-overridable in JS — the override is a call-site parameter).
pub const STREAM_STALL_TIMEOUT_MS: i64 = 360 * 1000;
/// Disconnect abort delay (`streamHandler.js:49-51`).
pub const DISCONNECT_ABORT_DELAY_MS: i64 = 500;

/// `${symbol} ${provider}/{model} · ${status} · ${durationMs}ms`
/// (`streamHandler.js:29` log-line core).
pub fn status_line(symbol: &str, provider: &str, model: &str, status: &str, duration_ms: i64) -> String {
    format!("{symbol} {provider}/{model} \u{00b7} {status} \u{00b7} {duration_ms}ms")
}

/// `createStreamController` — IO; stays JS.
pub fn create_stream_controller(options: Value) -> Result<Value, String> {
    let _ = &options;
    Err("js_only: createStreamController stays in JS (abort/timer IO)".to_string())
}

/// `createDisconnectAwareStream` — IO; stays JS.
pub fn create_disconnect_aware_stream(options: Value) -> Result<Value, String> {
    let _ = &options;
    Err("js_only: createDisconnectAwareStream stays in JS (stream IO)".to_string())
}
