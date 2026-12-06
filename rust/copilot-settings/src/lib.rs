//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound GET/POST/DELETE handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `has9RouterConfig(config)` / `get9RouterEntry(config)` (`route.js:34,39`).
pub fn has_9_router_config(config: &Value) -> bool {
    port::has_9_router_config(config)
}

/// First `9Router` entry or `None`.
pub fn get_9_router_entry(config: &Value) -> Option<Value> {
    port::get_9_router_entry(config)
}
