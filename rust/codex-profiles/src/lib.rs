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

/// `isValidProfileName(name)` (`route.js:10`).
pub fn is_valid_profile_name(name: &Value) -> bool {
    port::is_valid_profile_name(name)
}

/// `isValidModel(model)` (`route.js:14`).
pub fn is_valid_model(model: &Value) -> bool {
    port::is_valid_model(model)
}
