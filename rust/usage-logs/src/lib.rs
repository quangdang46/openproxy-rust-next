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

/// Fixed `getRecentLogs` limit (`route.js:6`): 200.
pub const RECENT_LOGS_LIMIT: u32 = port::RECENT_LOGS_LIMIT;

/// Logs pass through verbatim (`route.js:7`).
pub fn shape_logs(logs: Value) -> Value {
    port::shape_logs(logs)
}

/// Fetch-failure error body (`route.js:11`).
pub fn logs_error() -> Value {
    port::logs_error()
}
