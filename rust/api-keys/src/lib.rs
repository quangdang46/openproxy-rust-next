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

/// `POST` name validation (`route.js:24`).
pub fn validate_create_key_name(body: &Value) -> Value {
    port::validate_create_key_name(body)
}

/// POST 201-response shaping (`route.js:32`).
pub fn shape_created_key(created: &Value) -> Value {
    port::shape_created_key(created)
}
