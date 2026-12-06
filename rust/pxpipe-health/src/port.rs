//! Pure cores ported from
//! `src/app/api/pxpipe/health/route.js` + the health-check result
//! shapes in `src/lib/pxpipe/service.js` (`runHealthCheck`
//! checklist); install/module/self-test probes stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Failed-check accumulator (`service.js:26`).
pub fn fail_body(checks: &[Value], error: &str) -> Value {
    json!({"healthy": false, "checks": checks, "error": error})
}

/// Successful health result (`service.js:48`).
pub fn healthy_body(checks: &[Value]) -> Value {
    json!({"healthy": true, "checks": checks, "error": null})
}

/// One checklist entry (`service.js:29,34,36,42,44`).
pub fn check(id: &str, label: &str, ok: bool, detail: Option<&str>) -> Value {
    json!({"id": id, "label": label, "ok": ok, "detail": detail.map(|d| json!(d)).unwrap_or(Value::Null)})
}

/// Route catch body (`route.js:11`).
pub fn error_body(error: &str) -> (u16, Value) {
    (500, json!({"healthy": false, "checks": [], "error": error}))
}

/// POST/GET handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (health probes) stays JS".to_string())
}
