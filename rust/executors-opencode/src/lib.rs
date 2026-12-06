//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `hasValidOpencodeVersion(ua)` (`opencode.js:67`).
pub fn has_valid_opencode_version(ua: &Value) -> bool {
    port::has_valid_opencode_version(ua)
}

/// `descendingTimeHex(time, counter)` (`opencode.js:95`).
pub fn descending_time_hex(time: u64, counter_value: u64) -> String {
    port::descending_time_hex(time, counter_value)
}

/// `OPENCODE_SESSION_RE` shape check (`opencode.js:27`).
pub fn is_opencode_session_id(s: &str) -> bool {
    port::is_opencode_session_id(s)
}

/// `normalizeSession(value)` (`opencode.js:146`).
pub fn normalize_session(value: &Value) -> Option<String> {
    port::normalize_session(value)
}
