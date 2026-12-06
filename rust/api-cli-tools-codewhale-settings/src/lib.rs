//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound GET/POST/DELETE handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

/// `has9RouterConfig(content)` (`route.js:33`).
pub fn has_9_router_config(content: &str) -> bool {
    port::has_9_router_config(content)
}

/// Base-URL `/v1` normalisation used by the POST handler.
pub fn normalize_base_url_v1(base_url: &str) -> String {
    port::normalize_base_url_v1(base_url)
}
