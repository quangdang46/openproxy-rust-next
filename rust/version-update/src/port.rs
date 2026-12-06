//! Pure gate ported from `src/app/api/version/update/route.js`
//! (production-only check + bodies); kill/spawn/exit stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Gate (`route.js:5`): only `"production"` may update.
pub fn update_gate(node_env: &str) -> Result<(), (u16, Value)> {
    if node_env != "production" {
        return Err((
            403,
            json!({"success": false, "message": "Update is only available in production build (9router CLI)"}),
        ));
    }
    Ok(())
}

/// Success body (`route.js:17`).
pub fn success_body() -> Value {
    json!({"success": true, "message": "Updater started. This app will exit shortly."})
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (process IO) stays JS".to_string())
}
