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

/// POST input normalisation (`route.js:18-21`).
pub fn normalize_import_input(body: &Value, uuid_fallback: &str) -> Value {
    port::normalize_import_input(body, uuid_fallback)
}
