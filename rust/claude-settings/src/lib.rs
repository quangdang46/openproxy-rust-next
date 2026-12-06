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

/// `buildExaMcpEntry()` (`route.js:15`).
pub fn build_exa_mcp_entry() -> Value {
    port::build_exa_mcp_entry()
}

/// `has9Router = !!(settings?.env?.ANTHROPIC_BASE_URL)` (`route.js:104`).
pub fn has_9_router(settings: &Value) -> bool {
    port::has_9_router(settings)
}
