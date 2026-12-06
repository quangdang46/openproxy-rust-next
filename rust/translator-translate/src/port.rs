//! Pure cores ported from
//! `src/app/api/translator/translate/route.js` (step dispatch
//! pre-checks, `body.body || body` unwrap, stream flag, active
//! connection pick, credentials projection); format detection,
//! translation and executor IO stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// Outer pre-check (`route.js:11`): `!step || !body` →
/// `{"success": false, "error": "Step and body required"}`.
pub fn outer_precheck(body: &Value) -> Option<Value> {
    let step_ok = body.get("step").is_some_and(truthy);
    let body_ok = body.get("body").is_some_and(truthy);
    if !step_ok || !body_ok {
        Some(json!({"success": false, "error": "Step and body required"}))
    } else {
        None
    }
}

/// `body.body || body` (`route.js:18,28,44`): truthy nested body
/// wins, else the outer body itself.
pub fn unwrap_body(body: &Value) -> Value {
    match body.get("body") {
        Some(inner) if truthy(inner) => inner.clone(),
        _ => body.clone(),
    }
}

/// `stream` flag: `clientBody.stream !== false` (absent ⇒ true).
pub fn stream_flag(body: &Value) -> bool {
    body.get("stream") != Some(&Value::Bool(false))
}

/// Step-3 pre-check (`route.js:47`): provider/model required.
pub fn step3_precheck(body: &Value) -> Option<Value> {
    let provider_ok = body.get("provider").is_some_and(truthy);
    let model_ok = body.get("model").is_some_and(truthy);
    if !provider_ok || !model_ok {
        Some(json!({"success": false, "error": "provider and model required"}))
    } else {
        None
    }
}

/// `connections.find(c => c.isActive !== false)` (`route.js:61`):
/// first connection whose `isActive` is not literally `false`.
pub fn first_active_connection(connections: &[Value]) -> Option<Value> {
    connections
        .iter()
        .find(|c| c.get("isActive") != Some(&Value::Bool(false)))
        .cloned()
}

/// Step-3 credentials projection (`route.js:66`): the seven fields
/// copied verbatim (absent → `undefined`, omitted here as null).
pub fn project_credentials(connection: &Value) -> Value {
    let get = |k: &str| connection.get(k).cloned().unwrap_or(Value::Null);
    json!({
        "apiKey": get("apiKey"),
        "accessToken": get("accessToken"),
        "refreshToken": get("refreshToken"),
        "copilotToken": get("copilotToken"),
        "projectId": get("projectId"),
        "providerSpecificData": get("providerSpecificData"),
    })
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (translate/executor IO) stays JS".to_string())
}
