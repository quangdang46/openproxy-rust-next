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

/// Query guard (`route.js:11`).
pub fn validate_suggested_query(url: Option<&str>, filter_type: Option<&str>) -> Result<(), Value> {
    port::validate_suggested_query(url, filter_type)
}

/// Payload normalization (`route.js:26`).
pub fn normalize_catalog_payload(json: &Value) -> Vec<Value> {
    port::normalize_catalog_payload(json)
}

/// `openrouter-free` filter (`filters.js:10`).
pub fn filter_openrouter_free(models: &[Value]) -> Vec<Value> {
    port::filter_openrouter_free(models)
}

/// `opencode-free` filter (`filters.js:21`).
pub fn filter_opencode_free(models: &[Value]) -> Vec<Value> {
    port::filter_opencode_free(models)
}

/// `opencode-go` filter (`filters.js:28`).
pub fn filter_opencode_go(models: &[Value]) -> Vec<Value> {
    port::filter_opencode_go(models)
}

/// `mimo-free` filter (`filters.js:34`).
pub fn filter_mimo_free(models: &[Value]) -> Vec<Value> {
    port::filter_mimo_free(models)
}

/// `minimax-code` filter (`filters.js:42`).
pub fn filter_minimax_code(raw: &[Value]) -> Vec<Value> {
    port::filter_minimax_code(raw)
}

/// `airforce-free` filter (`filters.js:53`).
pub fn filter_airforce_free(models: &[Value]) -> Vec<Value> {
    port::filter_airforce_free(models)
}

/// Filter dispatch (`filters.js:9`).
pub fn apply_filter(filter_type: &str, models: &[Value]) -> Result<Vec<Value>, String> {
    port::apply_filter(filter_type, models)
}
