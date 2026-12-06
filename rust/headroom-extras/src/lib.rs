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

/// `?log=1` mode test (`route.js:10`).
pub fn is_log_mode(log_param: Option<&str>) -> bool {
    port::is_log_mode(log_param)
}

/// POST/DELETE `extras` body shaping (`route.js:25`).
pub fn requested_extras(body: &Value) -> Vec<Value> {
    port::requested_extras(body)
}

/// POST error-code -> HTTP status (`route.js:30`).
pub fn post_error_status(code: Option<&str>) -> u16 {
    port::post_error_status(code)
}

/// DELETE error-code -> HTTP status (`route.js:42`).
pub fn delete_error_status(code: Option<&str>) -> u16 {
    port::delete_error_status(code)
}
