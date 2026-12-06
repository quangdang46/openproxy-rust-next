//! Pure gate ported from `src/app/api/shutdown/route.js`
//! (production ban + Bearer secret check); `process.exit` stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Gate verdict: `Ok(())` may shut down; `Err((status, body))` is
/// the rejection (`route.js:5-14`). Env/headers are parameters.
pub fn shutdown_gate(node_env: &str, secret: Option<&str>, authorization: Option<&str>) -> Result<(), (u16, Value)> {
    if node_env == "production" {
        return Err((403, json!({"success": false, "message": "Not allowed in production"})));
    }
    match secret {
        None => Err((401, json!({"success": false, "message": "Unauthorized"}))),
        Some(s) => {
            let expected = format!("Bearer {s}");
            if authorization == Some(expected.as_str()) {
                Ok(())
            } else {
                Err((401, json!({"success": false, "message": "Unauthorized"})))
            }
        }
    }
}

/// Success body (`route.js:15`).
pub fn success_body() -> Value {
    json!({"success": true, "message": "Shutting down..."})
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (process exit) stays JS".to_string())
}
