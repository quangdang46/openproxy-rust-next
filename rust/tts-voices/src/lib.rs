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

/// Query defaults (`route.js:11`).
pub fn parse_query(request: &Value) -> (String, Option<String>, Option<String>) {
    port::parse_query(request)
}

/// Status selection (`route.js:13`).
pub fn status_for(data: &Value) -> u16 {
    port::status_for(data)
}

/// Error body (`route.js:15`).
pub fn error_body(message: &str) -> Value {
    port::error_body(message)
}
