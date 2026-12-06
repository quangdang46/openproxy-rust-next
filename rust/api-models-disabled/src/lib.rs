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

/// GET response shaping over the disabled map (`route.js:12`).
pub fn shape_get_disabled(all: &Value, provider_alias: Option<&str>) -> Value {
    port::shape_get_disabled(all, provider_alias)
}

/// POST validation (`route.js:24`).
pub fn validate_disable(body: &Value) -> Option<Value> {
    port::validate_disable(body)
}

/// DELETE validation (`route.js:41`).
pub fn validate_enable(provider_alias: Option<&Value>) -> Option<Value> {
    port::validate_enable(provider_alias)
}

/// DELETE `ids` argument shaping (`route.js:44`).
pub fn shape_enable_ids(id: Option<&str>) -> Value {
    port::shape_enable_ids(id)
}
