//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

/// `parsePortFromUrl(url)` (`route.js:8`).
pub fn parse_port_from_url(url: &str) -> Option<i64> {
    port::parse_port_from_url(url)
}
