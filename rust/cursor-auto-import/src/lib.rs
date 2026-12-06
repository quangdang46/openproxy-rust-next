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

/// `normalize(value)` (`route.js:65`).
pub fn normalize(value: &Value) -> Value {
    port::normalize(value)
}

/// CLI `normalize(raw)` (`route.js:121`, trims first).
pub fn normalize_trimmed(raw: &str) -> String {
    port::normalize_trimmed(raw)
}
