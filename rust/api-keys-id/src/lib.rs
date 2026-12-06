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

/// PUT `updateData` shaping (`route.js:32`); access must already
/// be validated by shared-utils `validateKeyAccessInput`.
pub fn shape_key_update(body: &Value, access_checked: Option<&Value>) -> Value {
    port::shape_key_update(body, access_checked)
}

/// 404 verdict for a missing key (`route.js:28`).
pub fn key_not_found_error(existing: Option<&Value>) -> Option<Value> {
    port::key_not_found_error(existing)
}
