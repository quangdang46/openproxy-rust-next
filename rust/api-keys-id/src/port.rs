//! Pure core of `src/app/api/keys/[id]/route.js`: PUT update
//! shaping (`route.js:32-38`). `validateKeyAccessInput` is already
//! ported in `rust/shared-utils` and is NOT duplicated here — the
//! already-checked access value is passed in. GET/PUT/DELETE
//! handlers (DB IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// PUT update shaping (`route.js:32-38`): builds `updateData` from
/// the fields present (`!== undefined`) in the body. `isActive` is
/// copied verbatim; `access` is replaced by the pre-validated value
/// (`checked.value` from `validateKeyAccessInput`, shared-utils).
/// `access_checked` is only consulted when `access` is present.
pub fn shape_key_update(body: &Value, access_checked: Option<&Value>) -> Value {
    let mut update = Map::new();
    if let Some(v) = body.get("isActive") {
        if !v.is_null() {
            update.insert("isActive".into(), v.clone());
        }
    }
    if let Some(v) = body.get("access") {
        if !v.is_null() {
            if let Some(checked) = access_checked {
                update.insert("access".into(), checked.clone());
            }
        }
    }
    Value::Object(update)
}

/// Existing-key check verdict (`route.js:28-30,55-57`): a falsy
/// stored key means 404 `"Key not found"`. Pass the looked-up key
/// (or null) in; returns the error object or null when found.
pub fn key_not_found_error(existing: Option<&Value>) -> Option<Value> {
    // JS `!key`: null/absent/false/0/"" are all "not found".
    let falsy = match existing {
        None | Some(Value::Null) | Some(Value::Bool(false)) => true,
        Some(Value::String(s)) => s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        _ => false,
    };
    if falsy {
        Some(json!({"error": "Key not found"}))
    } else {
        None
    }
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value, arg1: Value) -> Result<Value, String> {
    let _ = (&request, &arg1);
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// PUT handler — IO; stays JS.
pub async fn put(request: Value, arg1: Value) -> Result<Value, String> {
    let _ = (&request, &arg1);
    Err("js_only: PUT route handler (DB IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete(request: Value, arg1: Value) -> Result<Value, String> {
    let _ = (&request, &arg1);
    Err("js_only: DELETE route handler (DB IO) stays JS".to_string())
}
