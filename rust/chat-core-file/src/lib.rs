//! Chat core file helpers — real-Rust port, migrated off the rust-anything
//! JS-semantics scaffold. Typed API delegates to the graduated
//! `port::` implementation; `src/wire.rs` + `src/napi.rs` stay
//! behind the non-default `napi-compat` feature for the JS
//! transition. `js-bridge` is a plain dependency because `port.rs`
//! uses its JS-semantics helpers (`crate::js`).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! `cases.jsonl` corpus; `tests/unit.rs` pins corpus-derived
//! expectations. Errors carry the JS message verbatim
//! (`Err(String)`); comparisons in tests are modulo the
//! `TypeError: ` prefix and int/float normalization.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `strip_continuity_fields` — delegates to the graduated `port::` implementation.
pub fn strip_continuity_fields(body: &Value) -> Result<Value, String> {
    port::strip_continuity_fields(body.clone())
}

/// `is_token_expiring_soon` — delegates to the graduated `port::` implementation.
pub fn is_token_expiring_soon(expires_at: &Value, buffer_ms: &Value) -> Result<Value, String> {
    port::is_token_expiring_soon(expires_at.clone(), buffer_ms.clone())
}
