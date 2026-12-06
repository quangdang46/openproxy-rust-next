//! Pure core ported from `src/app/api/pxpipe/stop/route.js`
//! (`{stopped, ...status}` success overlay); unload/status IO
//! stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Success body (`route.js:12`): `stopped` flag merged ahead of
/// the live status object.
pub fn stop_body(was_loaded: bool, status: &Value) -> Value {
    let mut out = serde_json::Map::new();
    out.insert("stopped".to_string(), Value::Bool(was_loaded));
    if let Some(o) = status.as_object() {
        for (k, v) in o { out.insert(k.clone(), v.clone()); }
    }
    Value::Object(out)
}

/// Catch body (`route.js:14`).
pub fn error_body(message: &str) -> (u16, Value) {
    (500, json!({"error": message}))
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (module unload IO) stays JS".to_string())
}
