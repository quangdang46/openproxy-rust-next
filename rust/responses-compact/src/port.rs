//! Pure core ported from
//! `src/app/api/v1/responses/compact/route.js` (`_compact` flagging
//! + CORS headers); translator init and chat pipeline stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// CORS headers (`route.js:14-20`).
pub fn cors_headers() -> Value {
    json!({
        "Access-Control-Allow-Origin": "*",
        "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
        "Access-Control-Allow-Headers": "*",
    })
}

/// Sets `body._compact = true` (`route.js:27`): only on objects;
/// non-objects pass through unchanged (JS property set is a no-op
/// there in sloppy terms but the route re-serialises the body, so
/// the flag only lands on objects).
pub fn flag_compact(body: &Value) -> Value {
    match body.as_object() {
        Some(obj) => {
            let mut out = obj.clone();
            out.insert("_compact".to_string(), Value::Bool(true));
            Value::Object(out)
        }
        None => body.clone(),
    }
}

/// OPTIONS handler — stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (chat pipeline) stays JS".to_string())
}

#[allow(dead_code)]
fn _anchor(_: Map<String, Value>) {}
