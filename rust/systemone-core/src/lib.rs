//! Real-Rust port for `systemone-core`, migrated off the rust-anything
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
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `build_systemone_url` — delegates to the graduated `port::` implementation.
pub fn build_systemone_url(override_: &Value, cfg: &Value) -> Result<Value, String> {
    port::build_systemone_url(override_.clone(), cfg.clone())
}
