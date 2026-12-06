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

/// `sanitizeSiteName(raw)` (`route.js:13`); the fallback stamp
/// stands in for `Date.now().toString(36)`.
pub fn sanitize_site_name(raw: &Value, fallback_stamp: &str) -> String {
    port::sanitize_site_name(raw, fallback_stamp)
}
