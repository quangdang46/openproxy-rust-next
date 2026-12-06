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

/// GET response shaping from settings (`route.js:7`).
pub fn shape_require_login(settings: &Value) -> Value {
    port::shape_require_login(settings)
}

/// GET catch fallback (`route.js:13`).
pub fn shape_require_login_fallback() -> Value {
    port::shape_require_login_fallback()
}
