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

/// `resolveCustomModelTransport` lookup (`stt.js:28`).
pub fn resolve_custom_model_transport(custom_models: &[Value], provider: &str, model: &str) -> Option<String> {
    port::resolve_custom_model_transport(custom_models, provider, model)
}
