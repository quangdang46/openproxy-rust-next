//! Pure cores ported from `src/app/api/pxpipe/logs/route.js`
//! (`limit` parsing/clamp, reversed-events envelope); log/event
//! IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `Math.min(Number(searchParams.get("limit")) || 100, 500)`
/// (`route.js:9`): JS `Number()` semantics, `|| 100` fallback,
/// cap 500. Negative limits pass through `Math.min` untouched in
/// JS (the events reader handles them); preserved here.
pub fn parse_limit(raw: Option<&str>) -> f64 {
    let n = raw.and_then(js_number).unwrap_or(0.0);
    let with_default = if n == 0.0 || n.is_nan() { 100.0 } else { n };
    with_default.min(500.0)
}

fn js_number(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return Some(0.0);
    }
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return i64::from_str_radix(hex, 16).ok().map(|v| v as f64);
    }
    t.parse::<f64>().ok()
}

/// `{installLog, events: events.reverse()}` (`route.js:11`):
/// reverses a copy of the events array.
pub fn logs_envelope(install_log: &str, events: &[Value]) -> Value {
    let mut reversed: Vec<Value> = events.to_vec();
    reversed.reverse();
    json!({"installLog": install_log, "events": reversed})
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (log IO) stays JS".to_string())
}
