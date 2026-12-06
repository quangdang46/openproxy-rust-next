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

/// Quick-stats overlay (`route.js:15`).
pub fn overlay_quick(cached_stats: &Value, active_requests: &Value, recent_requests: &Value, error_provider: &Value) -> Value {
    port::overlay_quick(cached_stats, active_requests, recent_requests, error_provider)
}

/// Stats SSE frame (`route.js:18`).
pub fn stats_frame(stats: &Value) -> String {
    port::stats_frame(stats)
}

/// Keepalive ping frame (`route.js:44`).
pub fn ping_frame() -> &'static str {
    port::ping_frame()
}
