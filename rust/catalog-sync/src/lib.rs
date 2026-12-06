//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Catalog summary (`route.js:11-17`).
pub fn catalog_summary(parsed: &Value, bytes: u64) -> Value {
    port::catalog_summary(parsed, bytes)
}

/// GET body (`route.js:21`).
pub fn get_body(state: &Value, catalog: Option<&Value>) -> Value {
    port::get_body(state, catalog)
}

/// POST success body (`route.js:30`).
pub fn post_success_body(result: &Value) -> Value {
    port::post_success_body(result)
}

/// POST busy body (`route.js:28`).
pub fn post_busy_body(last_error: &str) -> Value {
    port::post_busy_body(last_error)
}
