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

/// `sanitizeCaps(caps)` (`route.js:8`).
pub fn sanitize_caps(caps: &Value) -> Value {
    port::sanitize_caps(caps)
}

/// `sanitizeTransport(transport, type)` (`route.js:23`).
pub fn sanitize_transport(transport: &Value, ty: &str) -> Value {
    port::sanitize_transport(transport, ty)
}
