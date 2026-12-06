//! Real-Rust port for `sse-antigravity-quota`, migrated off the rust-anything
//! JS-semantics scaffold. Typed API delegates to the graduated
//! `port::` implementation; `src/wire.rs` + `src/napi.rs` stay
//! behind the non-default `napi-compat` feature. `js-bridge` is a
//! plain dependency (`port.rs` uses `crate::js` helpers).
//!
//! Recorded-case verification: `tests/recorded.rs` replays
//! `cases.jsonl`; `tests/unit.rs` pins corpus-derived expectations.
//! Errors carry the JS message verbatim (`Err(String)`); test
//! comparison is modulo the `TypeError: ` prefix and int/float
//! normalization.

pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `get_antigravity_model_family` — delegates to the graduated `port::` implementation.
pub fn get_antigravity_model_family(model: &Value) -> Result<Value, String> {
    port::get_antigravity_model_family(model.clone())
}

/// `get_antigravity_model_quota` — delegates to the graduated `port::` implementation.
pub fn get_antigravity_model_quota(quotas: &Value, model: &Value) -> Result<Value, String> {
    port::get_antigravity_model_quota(quotas.clone(), model.clone())
}
