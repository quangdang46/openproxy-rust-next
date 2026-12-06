//! Pure core of `src/app/api/keys/route.js`: POST `name` validation
//! (`route.js:24`). GET/POST handlers (DB IO, machine-id lookup)
//! stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// JS truthiness for a JSON value (`!name`): falsy = null/absent,
/// `false`, `0`, `""` (and NaN, unrepresentable in JSON).
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// POST validation core (`route.js:21-26`): destructures `name` from
/// the body and rejects falsy names. On success returns the name
/// value verbatim (JS passes it uncoerced to `createApiKey`).
/// Returns `{"error": "Name is required"}` on failure.
pub fn validate_create_key_name(body: &Value) -> Value {
    let name = body.get("name");
    if !js_truthy(name) {
        return json!({"error": "Name is required"});
    }
    json!({"name": name.cloned().unwrap_or(Value::Null)})
}

/// POST success-response shaping (`route.js:32-37`): picks
/// `key/name/id/machineId` from the created key. IO stays JS.
pub fn shape_created_key(created: &Value) -> Value {
    json!({
        "key": created.get("key").cloned().unwrap_or(Value::Null),
        "name": created.get("name").cloned().unwrap_or(Value::Null),
        "id": created.get("id").cloned().unwrap_or(Value::Null),
        "machineId": created.get("machineId").cloned().unwrap_or(Value::Null),
    })
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}
