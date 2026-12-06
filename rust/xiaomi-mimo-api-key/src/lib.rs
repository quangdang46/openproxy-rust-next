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
pub fn validate_api_key_input(body: &Value) -> Result<Value, Value> {
    port::validate_api_key_input(body)
}

/// Dedup predicate (`route.js:65`).
pub fn find_existing(
    connections: &[Value],
    uid: Option<&Value>,
    key: &str,
    session_only: bool,
    mimo_user_id: Option<&Value>,
    norm_region: Option<&str>,
) -> Option<Value> {
    port::find_existing(connections, uid, key, session_only, mimo_user_id, norm_region)
}

/// Create payload (`route.js:105`).
pub fn build_create_payload(body: &Value, validated: &Value, model_count: i64, now_ms: i64) -> Value {
    port::build_create_payload(body, validated, model_count, now_ms)
}

/// Update payload (`route.js:75`).
pub fn build_update_payload(body: &Value, existing: &Value, validated: &Value, model_count: i64) -> Value {
    port::build_update_payload(body, existing, validated, model_count)
}

/// Updated success body (`route.js:91`).
pub fn updated_body(existing: &Value, validated: bool, model_count: i64) -> Value {
    port::updated_body(existing, validated, model_count)
}

/// Created success body (`route.js:132`).
pub fn created_body(connection: &Value, validated: bool, model_count: i64) -> Value {
    port::created_body(connection, validated, model_count)
}
