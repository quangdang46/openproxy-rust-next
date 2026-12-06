//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `KIND_ENDPOINT[kind]` (`route.js:6`).
pub fn kind_endpoint(kind: &str) -> Option<&'static str> {
    port::kind_endpoint(kind)
}

/// `buildInfo(...)` (`route.js:18`).
pub fn build_info(alias: &str, provider_id: &str, model: &Value, kind: &str, provider_info: Option<&Value>) -> Value {
    port::build_info(alias, provider_id, model, kind, provider_info)
}
