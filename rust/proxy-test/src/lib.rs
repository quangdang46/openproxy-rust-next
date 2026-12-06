// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (a function
// in `port::` returning `js_only` is called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Probe input shaping (`route.js:8`).
pub fn probe_input(body: &Value) -> Value {
    port::probe_input(body)
}

/// Failure response shaping (`route.js:17`).
pub fn failure_body(result: &Value) -> (u16, Value) {
    port::failure_body(result)
}

/// Catch response shaping (`route.js:23`).
pub fn catch_body(name: Option<&str>, message: Option<&str>) -> Value {
    port::catch_body(name, message)
}
