//! Pure core of `src/app/api/combos/[id]/route.js`: PUT name
//! validation (`route.js:6,32-35`), duplicate verdict excluding
//! self (`route.js:39-41`), and rotation-reset name selection
//! (`route.js:53-54,74`). Handlers (DB IO, rotation service) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `VALID_NAME_REGEX = /^[a-zA-Z0-9_.\-]+$/` (`route.js:6`).
/// JS `RegExp.test` coerces its argument via `String()` first.
pub fn valid_combo_name(name: &Value) -> bool {
    let s = match name {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => return false,
    };
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

/// JS truthiness (`if (body.name)`, `if (prev?.name)`): falsy =
/// null/absent, `false`, `0`, `""`.
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// PUT format check (`route.js:32-35`): only when `body.name` is
/// truthy. Duplicate check is DB IO (stays JS); see
/// `combo_duplicate_error`. Returns the error object or null.
pub fn validate_update_name(body: &Value) -> Option<Value> {
    let name = body.get("name");
    if js_truthy(name) && !valid_combo_name(name.unwrap()) {
        return Some(json!({"error": "Name can only contain letters, numbers, -, _ and ."}));
    }
    None
}

/// Duplicate verdict (`route.js:39-41`): existing combo with a
/// different id (`existing.id !== id`, strict) blocks the rename;
/// same-id or no existing combo is fine.
pub fn combo_duplicate_error(existing: Option<&Value>, id: &Value) -> Option<Value> {
    let existing = existing?;
    if js_truthy(Some(existing)) && existing.get("id") != Some(id) {
        return Some(json!({"error": "Combo name already exists"}));
    }
    None
}

/// Rotation-reset names after PUT (`route.js:53-54`): the previous
/// name (when truthy) and the new name when it differs from the
/// previous one. The resets themselves are a JS service call.
pub fn rotation_reset_names(prev: Option<&Value>, combo: &Value) -> Vec<Value> {
    let mut names = Vec::new();
    let prev_name = prev.and_then(|p| p.get("name"));
    if js_truthy(prev_name) {
        names.push(prev_name.unwrap().clone());
    }
    let new_name = combo.get("name");
    if js_truthy(new_name) && new_name != prev_name {
        names.push(new_name.unwrap().clone());
    }
    names
}

/// Rotation-reset name after DELETE (`route.js:74`): `prev?.name`
/// when truthy.
pub fn delete_reset_name(prev: Option<&Value>) -> Option<Value> {
    let name = prev.and_then(|p| p.get("name"));
    if js_truthy(name) {
        name.cloned()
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
