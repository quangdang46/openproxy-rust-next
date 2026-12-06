//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `formatTimestamp` (`requestLogger.js:24`) over broken-down date parts.
pub fn format_timestamp(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32, ms: u32) -> String {
    port::format_timestamp(year, month, day, hour, minute, second, ms)
}

/// `(model || "unknown")` with `/` and `:` replaced (`requestLogger.js:47`).
pub fn safe_model(model: Option<&str>) -> String {
    port::safe_model(model)
}

/// `maskSensitiveHeaders` (`requestLogger.js:73`, pass-through).
pub fn mask_sensitive_headers(headers: Option<&Value>) -> Value {
    port::mask_sensitive_headers(headers)
}
