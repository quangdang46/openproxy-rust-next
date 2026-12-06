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

/// PUT required-field validation (`route.js:23`).
pub fn validate_set_alias(body: &Value) -> Option<Value> {
    port::validate_set_alias(body)
}

/// PUT success response shaping (`route.js:29`).
pub fn shape_set_alias_response(body: &Value) -> Value {
    port::shape_set_alias_response(body)
}

/// DELETE required-param validation (`route.js:42`).
pub fn validate_delete_alias(alias: Option<&Value>) -> Option<Value> {
    port::validate_delete_alias(alias)
}
