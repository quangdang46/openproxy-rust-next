//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::{Map, Value};

/// Success headers (`route.js:12-15`).
pub fn success_headers() -> Map<String, Value> {
    port::success_headers()
}

/// Error headers (`route.js:20-22`).
pub fn error_headers() -> Map<String, Value> {
    port::error_headers()
}

/// Error XML body (`route.js:18`).
pub fn error_body(message: &str) -> String {
    port::error_body(message)
}
