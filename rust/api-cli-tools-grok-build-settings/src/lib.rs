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

/// `has9RouterConfig(settings)` (`route.js:74`).
pub fn has_9_router_config(settings: &Value) -> bool {
    port::has_9_router_config(settings)
}

/// Explicit finite-positive branch of `normalizeContextWindow`.
pub fn explicit_context_window(value: &Value) -> Option<i64> {
    port::explicit_context_window(value)
}
