//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `limit` parse/clamp (`route.js:9`).
pub fn parse_limit(raw: Option<&str>) -> f64 {
    port::parse_limit(raw)
}

/// `{installLog, events: reversed}` envelope (`route.js:11`).
pub fn logs_envelope(install_log: &str, events: &[Value]) -> Value {
    port::logs_envelope(install_log, events)
}
