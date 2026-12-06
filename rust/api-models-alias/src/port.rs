//! Pure core of `src/app/api/models/alias/route.js`: PUT/DELETE
//! required-field validation (`route.js:23,42`) and PUT response
//! shaping (`route.js:29`). Handlers (DB IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// JS truthiness (`!model || !alias`): falsy = null/absent,
/// `false`, `0`, `""`.
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// PUT validation (`route.js:23-25`): both `model` and `alias`
/// must be truthy.
pub fn validate_set_alias(body: &Value) -> Option<Value> {
    if !js_truthy(body.get("model")) || !js_truthy(body.get("alias")) {
        return Some(json!({"error": "Model and alias required"}));
    }
    None
}

/// PUT success response (`route.js:29`): `{ success: true, model, alias }`.
pub fn shape_set_alias_response(body: &Value) -> Value {
    json!({
        "success": true,
        "model": body.get("model").cloned().unwrap_or(Value::Null),
        "alias": body.get("alias").cloned().unwrap_or(Value::Null),
    })
}

/// DELETE validation (`route.js:40-44`): the `alias` query param
/// (`searchParams.get` returns string|null) must be truthy.
pub fn validate_delete_alias(alias: Option<&Value>) -> Option<Value> {
    if !js_truthy(alias) {
        return Some(json!({"error": "Alias required"}));
    }
    None
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// PUT handler — IO; stays JS.
pub async fn put(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: PUT route handler (DB IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: DELETE route handler (DB IO) stays JS".to_string())
}
