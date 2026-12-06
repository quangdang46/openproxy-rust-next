// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (a function
// in `port::` returning `js_only` is called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `STATUS_CACHE_TTL_MS` (`route.js:4`).
pub const STATUS_CACHE_TTL_MS: i64 = port::STATUS_CACHE_TTL_MS;

/// Probe-cache staleness (`route.js:13`).
pub fn cache_stale(fetched_at_ms: Option<i64>, now_ms: i64) -> bool {
    port::cache_stale(fetched_at_ms, now_ms)
}

/// Response body overlay (`route.js:19`).
pub fn status_body(probes: &Value, download: &Value) -> Value {
    port::status_body(probes, download)
}
