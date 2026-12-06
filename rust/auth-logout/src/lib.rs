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

/// Extra cookies deleted on logout (`route.js:8`).
pub const EXTRA_COOKIES_TO_DELETE: [&str; 3] = port::EXTRA_COOKIES_TO_DELETE;

/// Success body (`route.js:11`).
pub fn logout_success() -> Value {
    port::logout_success()
}

/// `Cache-Control: no-store` (`route.js:11`).
pub fn logout_cache_control() -> &'static str {
    port::logout_cache_control()
}
