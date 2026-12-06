//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound GET/POST/DELETE handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `buildLocalBridgeEntries(names)` (`route.js:156`).
pub fn build_local_bridge_entries(local_plugin_names: &Value) -> Value {
    port::build_local_bridge_entries(local_plugin_names)
}

/// `buildCustomEntries(plugins)` (`route.js:182`).
pub fn build_custom_entries(custom_plugins: &Value) -> Value {
    port::build_custom_entries(custom_plugins)
}

/// `has9Router` (`route.js:261`: provider gateway + baseUrl).
pub fn has_9_router(config: &Value) -> bool {
    port::has_9_router(config)
}
