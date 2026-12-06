//! Pure core of `src/app/api/models/disabled/route.js`: GET
//! `providerAlias` filtering over the passed-in map (`route.js:12`),
//! POST validation (`route.js:24`), DELETE validation + id-list
//! shaping (`route.js:41-44`). Persistence (DB IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// JS truthiness: falsy = null/absent, `false`, `0`, `""`.
fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None => false,
        Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().map_or(false, |f| f != 0.0 && !f.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// GET response shaping (`route.js:12-13`): with a truthy
/// `providerAlias` param, `{ ids: all[providerAlias] || [] }`;
/// otherwise `{ disabled: all }`.
pub fn shape_get_disabled(all: &Value, provider_alias: Option<&str>) -> Value {
    if provider_alias.map_or(false, |p| !p.is_empty()) {
        let ids = all
            .get(provider_alias.unwrap())
            .filter(|v| js_truthy(Some(v)))
            .cloned()
            .unwrap_or_else(|| Value::Array(vec![]));
        return json!({"ids": ids});
    }
    json!({"disabled": all})
}

/// POST validation (`route.js:24-26`): `providerAlias` truthy and
/// `ids` an array (`Array.isArray`).
pub fn validate_disable(body: &Value) -> Option<Value> {
    let ids_is_array = matches!(body.get("ids"), Some(Value::Array(_)));
    if !js_truthy(body.get("providerAlias")) || !ids_is_array {
        return Some(json!({"error": "providerAlias and ids[] required"}));
    }
    None
}

/// DELETE validation (`route.js:41-43`): `providerAlias` required.
pub fn validate_enable(provider_alias: Option<&Value>) -> Option<Value> {
    if !js_truthy(provider_alias) {
        return Some(json!({"error": "providerAlias required"}));
    }
    None
}

/// DELETE argument shaping (`route.js:44`): `enableModels(pa, id ? [id] : [])`
/// — a truthy `id` param becomes a one-element list, else empty.
pub fn shape_enable_ids(id: Option<&str>) -> Value {
    match id {
        Some(s) if !s.is_empty() => json!([s]),
        _ => json!([]),
    }
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: DELETE route handler (DB IO) stays JS".to_string())
}
