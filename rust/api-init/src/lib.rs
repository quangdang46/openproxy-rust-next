//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

/// Response body (`route.js:3`).
pub fn initialized_body() -> &'static str {
    port::initialized_body()
}

/// Response status (`route.js:3`).
pub fn initialized_status() -> u16 {
    port::initialized_status()
}
