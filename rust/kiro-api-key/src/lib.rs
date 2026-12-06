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

/// POST validation (`route.js:15`).
pub fn validate_api_key_input(body: &Value) -> Result<String, Value> {
    port::validate_api_key_input(body)
}

/// `region || "us-east-1"` (`route.js:27`).
pub fn resolve_region(body: &Value) -> String {
    port::resolve_region(body)
}

/// DB payload shaping (`route.js:35`).
pub fn build_connection_payload(credential: &Value, email: Option<&Value>, now_ms: i64) -> Value {
    port::build_connection_payload(credential, email, now_ms)
}

/// POST success body (`route.js:51`).
pub fn success_body(connection: &Value) -> Value {
    port::success_body(connection)
}
