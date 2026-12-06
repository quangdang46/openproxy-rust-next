//! Pure core ported from
//! `src/app/api/version/shutdown/route.js` (success body);
//! `killAppProcesses` + delayed `process.exit` stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Success body (`route.js:10`).
pub fn success_body() -> Value {
    json!({"success": true, "message": "Shutting down for manual update..."})
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (process kill/exit) stays JS".to_string())
}
