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

/// `normalizeProxyConfig(body)` (`route.js:16`).
pub fn normalize_proxy_config(body: &Value) -> Value {
    port::normalize_proxy_config(body)
}

/// Pure half of `normalizeProxyPoolId` (`route.js:32`); `None`
/// means the JS side does the pool lookup.
pub fn normalize_proxy_pool_id(id: Option<&Value>) -> Option<String> {
    port::normalize_proxy_pool_id(id)
}
