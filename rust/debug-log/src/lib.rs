//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

/// `ts()` formatting (`debugLog.js:5-7`).
pub fn ts(hours: u32, minutes: u32, seconds: u32) -> String {
    port::ts(hours, minutes, seconds)
}

/// `isDev` env check (`debugLog.js:3`).
pub fn is_dev(node_env: Option<&str>) -> bool {
    port::is_dev(node_env)
}

/// The line `dbg` prints (`debugLog.js:11`).
pub fn format_line(tag: &str, msg: &str, time: &str, enabled: bool) -> String {
    port::format_line(tag, msg, time, enabled)
}
