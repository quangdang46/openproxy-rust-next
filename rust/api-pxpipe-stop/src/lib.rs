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

/// Success overlay (`route.js:12`).
pub fn stop_body(was_loaded: bool, status: &Value) -> Value {
    port::stop_body(was_loaded, status)
}

/// Catch body (`route.js:14`).
pub fn error_body(message: &str) -> (u16, Value) {
    port::error_body(message)
}
