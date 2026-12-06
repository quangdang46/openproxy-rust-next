//! Pure cores ported from
//! `src/app/api/mcp/[plugin]/message/route.js` (unknown-plugin
//! 404 body + error body); plugin registry and child send stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Unknown-plugin rejection (`route.js:9-11`).
pub fn unknown_plugin_body(plugin: &str) -> (u16, Value) {
    (404, json!({"error": format!("Unknown plugin: {plugin}")}))
}

/// Catch body (`route.js:17`): parse/send failure message.
pub fn error_body(message: Option<&str>) -> (u16, Value) {
    (500, json!({"error": message.unwrap_or("")}))
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value, arg1: Value) -> Result<Value, String> {
    let _ = (&request, &arg1);
    Err("js_only: POST route handler (plugin IO) stays JS".to_string())
}
