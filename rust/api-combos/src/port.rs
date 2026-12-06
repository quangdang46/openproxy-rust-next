//! Pure core of `src/app/api/combos/route.js`: name validation
//! (`route.js:7,26-33`) and POST body shaping (`route.js:41`).
//! GET/POST handlers (DB IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `VALID_NAME_REGEX = /^[a-zA-Z0-9_.\-]+$/` (`route.js:7`).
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

/// JS truthiness (`!name`): falsy = null/absent, `false`, `0`, `""`.
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// POST validation core (`route.js:26-33`): required-name check,
/// then format check. Duplicate-name check (`route.js:36-39`) is
/// DB IO and stays JS. Returns the error object or null.
pub fn validate_combo_name(body: &Value) -> Option<Value> {
    let name = body.get("name");
    if !js_truthy(name) {
        return Some(json!({"error": "Name is required"}));
    }
    if !valid_combo_name(name.unwrap()) {
        return Some(json!({"error": "Name can only contain letters, numbers, -, _ and ."}));
    }
    None
}

/// Duplicate-name verdict (`route.js:36-39`): a truthy existing
/// combo means `"Combo name already exists"`.
pub fn combo_duplicate_error(existing: Option<&Value>) -> Option<Value> {
    if js_truthy(existing) {
        Some(json!({"error": "Combo name already exists"}))
    } else {
        None
    }
}

/// POST body shaping (`route.js:41`): `{ name, models: models || [], kind: kind || null }`.
pub fn shape_create_combo(body: &Value) -> Value {
    let models = match body.get("models") {
        Some(v) if js_truthy(Some(v)) => v.clone(),
        _ => Value::Array(vec![]),
    };
    let kind = match body.get("kind") {
        Some(v) if js_truthy(Some(v)) => v.clone(),
        _ => Value::Null,
    };
    let mut m = Map::new();
    m.insert("name".into(), body.get("name").cloned().unwrap_or(Value::Null));
    m.insert("models".into(), models);
    m.insert("kind".into(), kind);
    Value::Object(m)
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
