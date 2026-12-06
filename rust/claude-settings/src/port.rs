//! Pure helpers ported from
//! `src/app/api/cli-tools/claude-settings/route.js`
//! (`buildExaMcpEntry`, the `has9Router` env check); GET/POST/DELETE
//! handlers (fs/exec IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// Exa plugin transport/url — `DEFAULT_PLUGINS` entry named `exa`
/// (`coworkPlugins.js:5-13`).
pub const EXA_TRANSPORT: &str = "http";
pub const EXA_URL: &str = "https://mcp.exa.ai/mcp";

/// `buildExaMcpEntry()` (`route.js:15`).
pub fn build_exa_mcp_entry() -> Value {
    json!({"type": EXA_TRANSPORT, "url": EXA_URL})
}

/// `has9Router = !!(settings?.env?.ANTHROPIC_BASE_URL)` (`route.js:104`).
pub fn has_9_router(settings: &Value) -> bool {
    settings
        .get("env")
        .and_then(|e| e.get("ANTHROPIC_BASE_URL"))
        .is_some_and(|v| match v {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
            Value::String(s) => !s.is_empty(),
            _ => true,
        })
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (fs/exec IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs/exec IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}

// ponytail: warn-free anchor for Map import used by json! expansion paths.
#[allow(dead_code)]
fn _anchor() -> Map<String, Value> {
    Map::new()
}
