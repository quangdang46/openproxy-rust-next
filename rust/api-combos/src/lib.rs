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

/// `VALID_NAME_REGEX.test(name)` (`route.js:7`).
pub fn valid_combo_name(name: &Value) -> bool {
    port::valid_combo_name(name)
}

/// POST required/format validation (`route.js:26`).
pub fn validate_combo_name(body: &Value) -> Option<Value> {
    port::validate_combo_name(body)
}

/// Duplicate-name verdict (`route.js:38`).
pub fn combo_duplicate_error(existing: Option<&Value>) -> Option<Value> {
    port::combo_duplicate_error(existing)
}

/// `createCombo` argument shaping (`route.js:41`).
pub fn shape_create_combo(body: &Value) -> Value {
    port::shape_create_combo(body)
}
