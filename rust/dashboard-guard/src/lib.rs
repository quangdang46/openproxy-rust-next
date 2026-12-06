//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `isLoopbackHostname(h)` (`dashboardGuard.js:105`).
pub fn is_loopback_hostname(h: Option<&str>) -> bool {
    port::is_loopback_hostname(h)
}

/// `isPublicLlmApi(pathname)` (`dashboardGuard.js:141`).
pub fn is_public_llm_api(pathname: &str) -> bool {
    port::is_public_llm_api(pathname)
}

/// `isPublicApi(pathname)` (`dashboardGuard.js:195`).
pub fn is_public_api(pathname: &str) -> bool {
    port::is_public_api(pathname)
}

/// `extractApiKey(...)` (`dashboardGuard.js:145`).
pub fn extract_api_key(headers: &Value, query: &Value) -> Option<String> {
    port::extract_api_key(headers, query)
}
