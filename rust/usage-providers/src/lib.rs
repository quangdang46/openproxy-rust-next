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

/// Per-provider name resolution (`route.js:23`).
pub fn resolve_provider_name(
    provider_id: &Value,
    node_name: Option<&Value>,
    config_name: Option<&Value>,
) -> Value {
    port::resolve_provider_name(provider_id, node_name, config_name)
}

/// `{ providers }` response shaping (`route.js:33`).
pub fn shape_providers(provider_ids: &[Value], node_map: &Value, config_names: &Value) -> Value {
    port::shape_providers(provider_ids, node_map, config_names)
}
