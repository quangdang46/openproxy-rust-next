// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Password gate (`route.js:18`).
pub fn sudo_gate(is_windows: bool, is_brew: bool, sudo_password: &str) -> Result<(), (u16, Value)> { port::sudo_gate(is_windows, is_brew, sudo_password) }
/// SSE frame (`route.js:38`).
pub fn sse_frame(event: &str, data: &Value) -> String { port::sse_frame(event, data) }
/// Progress data (`route.js:50`).
pub fn progress_data(message: &str) -> Value { port::progress_data(message) }
/// Done data (`route.js:52`).
pub fn done_data(auth_url: Option<&str>) -> Value { port::done_data(auth_url) }
/// Error data (`route.js:56`).
pub fn error_data(message: &str) -> Value { port::error_data(message) }
