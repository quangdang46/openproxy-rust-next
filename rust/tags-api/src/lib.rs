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

/// `CORS_HEADERS` (`route.js:3-7`).
pub fn cors_headers() -> Map<String, Value> {
    port::cors_headers()
}

/// GET body (`route.js:14`).
pub fn get_body(ollama_models: &Value) -> String {
    port::get_body(ollama_models)
}

/// GET headers (`route.js:15`).
pub fn get_headers() -> Map<String, Value> {
    port::get_headers()
}
