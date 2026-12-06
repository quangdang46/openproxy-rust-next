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

/// Stall timeout default (`runtimeConfig.js:55`).
pub const STREAM_STALL_TIMEOUT_MS: i64 = port::STREAM_STALL_TIMEOUT_MS;
/// Disconnect abort delay (`streamHandler.js:49`).
pub const DISCONNECT_ABORT_DELAY_MS: i64 = port::DISCONNECT_ABORT_DELAY_MS;
/// Status log line (`streamHandler.js:29`).
pub fn status_line(symbol: &str, provider: &str, model: &str, status: &str, duration_ms: i64) -> String { port::status_line(symbol, provider, model, status, duration_ms) }
