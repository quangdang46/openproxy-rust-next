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

/// `has9RouterConfig(config)`.
pub fn has_9_router_config(config: &Value) -> bool {
    port::has_9_router_config(config)
}

/// `build9RouterConfig(baseUrl, apiKey, model)`.
pub fn build_9_router_config(base_url: &str, api_key: &str, model: &str) -> String {
    port::build_9_router_config(base_url, api_key, model)
}
