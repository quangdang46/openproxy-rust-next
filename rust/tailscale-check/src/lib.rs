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

/// `PROBE_TIMEOUT_MS` (`route.js:10`).
pub const PROBE_TIMEOUT_MS: i64 = port::PROBE_TIMEOUT_MS;
/// GET body (`route.js:50`).
pub fn status_body(installed: bool, brew_available: bool, custom_daemon_running: bool, system_daemon_running: bool, logged_in_probe: bool, platform: &str, has_cached_password: bool) -> Value { port::status_body(installed, brew_available, custom_daemon_running, system_daemon_running, logged_in_probe, platform, has_cached_password) }
/// Catch body (`route.js:52`).
pub fn error_body(message: &str) -> (u16, Value) { port::error_body(message) }
