//! Real-Rust port for `oauth-credential-manager`, migrated off the rust-anything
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

pub mod js;
pub mod num;
pub mod port;
pub mod time;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `get_credential_expiry_ms` — delegates to the graduated `port::` implementation.
pub fn get_credential_expiry_ms(credentials: &Value) -> Result<Value, String> {
    port::get_credential_expiry_ms(credentials.clone())
}

/// `get_credential_last_refresh_ms` — delegates to the graduated `port::` implementation.
pub fn get_credential_last_refresh_ms(credentials: &Value) -> Result<Value, String> {
    port::get_credential_last_refresh_ms(credentials.clone())
}

/// `is_codex_refresh_stale` — delegates to the graduated `port::` implementation.
pub fn is_codex_refresh_stale(credentials: &Value, now_ms: Option<&Value>, max_age_ms: Option<&Value>) -> Result<Value, String> {
    port::is_codex_refresh_stale(credentials.clone(), now_ms.cloned(), max_age_ms.cloned())
}

/// `should_refresh_credentials` — delegates to the graduated `port::` implementation.
pub fn should_refresh_credentials(provider: &Value, credentials: &Value, now_ms: Option<&Value>) -> Result<Value, String> {
    port::should_refresh_credentials(provider.clone(), credentials.clone(), now_ms.cloned())
}

/// `merge_provider_specific_data` — delegates to the graduated `port::` implementation.
pub fn merge_provider_specific_data(existing: &Value, next: &Value) -> Result<Value, String> {
    port::merge_provider_specific_data(existing.clone(), next.clone())
}

/// `merge_refreshed_credentials` — delegates to the graduated `port::` implementation.
pub fn merge_refreshed_credentials(provider: &Value, current_credentials: &Value, refreshed_credentials: &Value, now_ms: Option<&Value>) -> Result<Value, String> {
    port::merge_refreshed_credentials(provider.clone(), current_credentials.clone(), refreshed_credentials.clone(), now_ms.cloned())
}
