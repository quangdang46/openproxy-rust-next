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

/// `addModel` (`route.js:25`): dedupes by name, fixed token limits.
pub fn add_model(models: &mut Value, seen: &mut Vec<String>, name: &str, display_name: &str, description: &str, methods: Option<Vec<String>>) {
    port::add_model(models, seen, name, display_name, description, methods)
}
