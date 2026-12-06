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

/// POST validation (`route.js:17`).
pub fn validate_import_input(body: &Value) -> Result<(String, String), Value> {
    port::validate_import_input(body)
}

/// POST DB-payload shaping (`route.js:43`).
pub fn build_connection_payload(token_data: &Value, user_info: Option<&Value>, now_ms: i64) -> Value {
    port::build_connection_payload(token_data, user_info, now_ms)
}

/// POST success body (`route.js:59`).
pub fn success_body(connection: &Value) -> Value {
    port::success_body(connection)
}

/// GET instructions body (`route.js:81`).
pub fn instructions_body(instructions: &Value) -> Value {
    port::instructions_body(instructions)
}
