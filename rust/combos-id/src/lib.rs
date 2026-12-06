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

/// `VALID_NAME_REGEX.test(name)` (`route.js:6`).
pub fn valid_combo_name(name: &Value) -> bool {
    port::valid_combo_name(name)
}

/// PUT format check when `body.name` is truthy (`route.js:32`).
pub fn validate_update_name(body: &Value) -> Option<Value> {
    port::validate_update_name(body)
}

/// Duplicate verdict excluding self (`route.js:39`).
pub fn combo_duplicate_error(existing: Option<&Value>, id: &Value) -> Option<Value> {
    port::combo_duplicate_error(existing, id)
}

/// Rotation-reset names after update (`route.js:53`).
pub fn rotation_reset_names(prev: Option<&Value>, combo: &Value) -> Vec<Value> {
    port::rotation_reset_names(prev, combo)
}

/// Rotation-reset name after delete (`route.js:74`).
pub fn delete_reset_name(prev: Option<&Value>) -> Option<Value> {
    port::delete_reset_name(prev)
}
