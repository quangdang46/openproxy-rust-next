//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `settings.headroomUrl || DEFAULT_HEADROOM_URL` (`route.js:10`).
pub fn resolve_headroom_url(settings: &Value, env_url: Option<&str>) -> String {
    port::resolve_headroom_url(settings, env_url)
}

/// `{...status, url, managedPid}` overlay (`route.js:13`).
pub fn overlay_status(status: &Value, url: &str, managed_pid: &Value) -> Value {
    port::overlay_status(status, url, managed_pid)
}
