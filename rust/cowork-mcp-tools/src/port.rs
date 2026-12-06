//! Pure cores ported from
//! `src/app/api/cli-tools/cowork-mcp-tools/route.js`
//! (timeout/header constants, JSON-RPC payloads, probe-result
//! shaping, SSE data-line extraction); the MCP probe itself
//! (fetch IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `TIMEOUT_MS` (`route.js:7`).
pub const TIMEOUT_MS: i64 = 8000;
/// `MCP-Protocol-Version` (`route.js:15`).
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// Base JSON-RPC headers (`route.js:12-16`).
pub fn base_headers() -> Value {
    json!({
        "Content-Type": "application/json",
        "Accept": "application/json, text/event-stream",
        "MCP-Protocol-Version": PROTOCOL_VERSION,
    })
}

/// `initialize` payload (`route.js:24-27`).
pub fn initialize_payload() -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": PROTOCOL_VERSION, "capabilities": {},
                       "clientInfo": {"name": "9router", "version": "1"}}})
}

/// `notifications/initialized` payload (`route.js:46`).
pub fn initialized_payload() -> Value {
    json!({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}})
}

/// `tools/list` payload (`route.js:54`).
pub fn tools_list_payload() -> Value {
    json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})
}

/// Auth-required verdict (`route.js:30-32,57-59`): 401/403.
pub fn is_auth_status(status: i64) -> bool {
    status == 401 || status == 403
}

/// Auth-required body (`route.js:31`).
pub fn auth_body() -> Value {
    json!({"requiresAuth": true, "tools": []})
}

/// Init-failure body (`route.js:33-35`).
pub fn init_error_body(status: i64) -> Value {
    json!({"error": format!("init {status}"), "tools": []})
}

/// SSE `data:` line extraction (`route.js:62-74`): parsed objects
/// with strict `id === 2` and a truthy `result`; first wins.
/// JS `/^data:\s*/` strips all leading whitespace after `data:`.
pub fn extract_sse_result(text: &str) -> Option<Value> {
    for line in text.split('\n') {
        if !line.starts_with("data:") { continue; }
        let payload = line.strip_prefix("data:").unwrap_or("");
        let payload = payload.trim_start_matches([' ', '\t', '\r']);
        if let Ok(obj) = serde_json::from_str::<Value>(payload) {
            let strict_two = matches!(obj.get("id"), Some(Value::Number(n)) if n.as_f64() == Some(2.0));
            if strict_two && obj.get("result").is_some_and(|r| !r.is_null() && r != &Value::Bool(false)) {
                return Some(obj);
            }
        }
    }
    None
}

/// Tools mapping (`route.js:75-78`): `name` passthrough,
/// `description` defaults to `""`.
pub fn map_tools(parsed: &Value) -> Value {
    let tools = parsed.get("result").and_then(|r| r.get("tools")).and_then(Value::as_array);
    let mapped: Vec<Value> = tools.map(|ts| ts.iter().map(|t| json!({
        "name": t.get("name").cloned().unwrap_or(Value::Null),
        "description": t.get("description").and_then(Value::as_str).unwrap_or(""),
    })).collect()).unwrap_or_default();
    json!({"tools": mapped})
}

/// Route catch body (`route.js:80`): AbortError → `"timeout"`.
pub fn error_body(name: Option<&str>, message: Option<&str>) -> Value {
    let error = if name == Some("AbortError") { "timeout".to_string() }
        else { message.unwrap_or("").to_string() };
    json!({"error": error, "tools": []})
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (MCP probe IO) stays JS".to_string())
}
