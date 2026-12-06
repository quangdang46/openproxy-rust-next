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
pub fn validate_import_input(body: &Value) -> Result<String, Value> {
    port::validate_import_input(body)
}

/// IDC branch selection (`route.js:23`).
pub fn resolve_idc_branch(body: &Value) -> Value {
    port::resolve_idc_branch(body)
}

/// DB payload shaping (`route.js:38`).
pub fn build_connection_payload(
    body: &Value,
    token_data: &Value,
    email: Option<&Value>,
    branch: &Value,
    now_ms: i64,
) -> Value {
    port::build_connection_payload(body, token_data, email, branch, now_ms)
}

/// POST success body (`route.js:54`).
pub fn success_body(connection: &Value) -> Value {
    port::success_body(connection)
}
