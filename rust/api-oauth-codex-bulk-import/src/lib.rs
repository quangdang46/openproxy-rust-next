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

/// Body normalization (`route.js:31`).
pub fn normalize_accounts(body: &Value) -> Result<Vec<Value>, String> {
    port::normalize_accounts(body)
}

/// Per-item shaping (`route.js:58`).
pub fn shape_codex_account(
    raw: &Value,
    jwt_info: Option<&Value>,
    now_ms: i64,
    now_iso: &str,
) -> Result<Value, String> {
    port::shape_codex_account(raw, jwt_info, now_ms, now_iso)
}

/// Bulk result tally (`route.js:120`).
pub fn bulk_results(outcomes: &[Result<Value, String>]) -> Value {
    port::bulk_results(outcomes)
}
