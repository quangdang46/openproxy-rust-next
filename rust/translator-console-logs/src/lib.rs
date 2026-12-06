//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// GET envelope (`route.js:9`).
pub fn get_envelope(logs: &Value) -> Value {
    port::get_envelope(logs)
}

/// DELETE envelope (`route.js:19`).
pub fn delete_envelope() -> Value {
    port::delete_envelope()
}
