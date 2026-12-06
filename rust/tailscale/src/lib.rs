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

/// `HEALTH_CHECK` (`config.js:2`).
pub const HEALTH_INTERVAL_MS: i64 = port::HEALTH_INTERVAL_MS;
pub const HEALTH_TIMEOUT_MS: i64 = port::HEALTH_TIMEOUT_MS;
pub const HEALTH_ENABLE_TIMEOUT_MS: i64 = port::HEALTH_ENABLE_TIMEOUT_MS;
pub const HEALTH_FETCH_TIMEOUT_MS: i64 = port::HEALTH_FETCH_TIMEOUT_MS;
pub const HEALTH_DNS_TIMEOUT_MS: i64 = port::HEALTH_DNS_TIMEOUT_MS;
/// Funnel-running verdict (`tailscale.js:165`).
pub fn funnel_running(stdout: &str) -> bool { port::funnel_running(stdout) }
/// SSE frame (`tailscale-install/route.js:44`).
pub fn sse_frame(event: &str, data: &Value) -> String { port::sse_frame(event, data) }
/// Install error mapping (`tailscale-install/route.js:56`).
pub fn install_error_message(message: &str) -> String { port::install_error_message(message) }
/// Sudo-required body (`tailscale-install/route.js:22`).
pub fn sudo_required_body() -> (u16, Value) { port::sudo_required_body() }
/// Install-done data (`tailscale-install/route.js:52`).
pub fn install_done_data(auth_url: Option<&str>) -> Value { port::install_done_data(auth_url) }
