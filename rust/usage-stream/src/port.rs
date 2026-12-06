//! Pure SSE framing/shaping ported from
//! `src/app/api/usage/stream/route.js` (quick-stats overlay,
//! keepalive ping); emitter/stream plumbing stays JS.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// `{...cachedStats, activeRequests, recentRequests, errorProvider}`
/// overlay (`route.js:15,32`).
pub fn overlay_quick(
    cached_stats: &Value,
    active_requests: &Value,
    recent_requests: &Value,
    error_provider: &Value,
) -> Value {
    let mut out = match cached_stats.as_object() {
        Some(o) => o.clone(),
        None => Map::new(),
    };
    out.insert("activeRequests".to_string(), active_requests.clone());
    out.insert("recentRequests".to_string(), recent_requests.clone());
    out.insert("errorProvider".to_string(), error_provider.clone());
    Value::Object(out)
}

/// Stats frame (`route.js:18,22,36`): `data: {json}\n\n`.
pub fn stats_frame(stats: &Value) -> String {
    format!("data: {}\n\n", serde_json::to_string(stats).unwrap_or_else(|_| "null".to_string()))
}

/// Keepalive ping (`route.js:44`).
pub fn ping_frame() -> &'static str {
    ": ping\n\n"
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (stream IO) stays JS".to_string())
}
