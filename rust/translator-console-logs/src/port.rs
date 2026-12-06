//! Response envelopes ported from
//! `src/app/api/translator/console-logs/route.js`; the log buffer
//! itself (module state) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// GET success envelope (`route.js:9`).
pub fn get_envelope(logs: &Value) -> Value {
    json!({"success": true, "logs": logs})
}

/// DELETE success envelope (`route.js:19`).
pub fn delete_envelope() -> Value {
    json!({"success": true})
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (log buffer) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (log buffer) stays JS".to_string())
}
