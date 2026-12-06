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

/// `path.filter(Boolean).join("/")` (`route.js:44`).
pub fn join_identifier(segments: &Value) -> String {
    port::join_identifier(segments)
}

/// `path.length === 1 ? KIND_SLUG_MAP[identifier] : null` (`route.js:46`).
pub fn kind_filter(segments: &Value, identifier: &str) -> Option<Vec<String>> {
    port::kind_filter(segments, identifier)
}

/// Single-model 404 body (`route.js:60`).
pub fn model_not_found_body(identifier: &str) -> Value {
    port::model_not_found_body(identifier)
}

/// Kind-list body (`route.js:51`).
pub fn models_list_body(data: &[Value]) -> Value {
    port::models_list_body(data)
}
