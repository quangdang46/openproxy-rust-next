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

/// Body normalization (`route.js:32`).
pub fn normalize_accounts(body: &Value) -> Result<Vec<Value>, String> {
    port::normalize_accounts(body)
}

/// Per-item shaping (`route.js:57`).
pub fn shape_grok_account(raw: &Value, decoded_email: Option<&Value>, now_ms: i64) -> Result<Value, String> {
    port::shape_grok_account(raw, decoded_email, now_ms)
}

/// Bulk tally (`route.js:110`).
pub fn bulk_results(total: usize, outcomes: &[Result<Value, String>]) -> Value {
    port::bulk_results(total, outcomes)
}
