//! Pure helpers ported from `src/app/api/models/catalog-sync/route.js`
//! (the catalog summary counts and the response body shapes); the
//! `CATALOG_FILE` fs read/stat, the sync-state access, the catalog
//! sync and the `NextResponse` construction stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// Catalog summary (`route.js:11-17`): `syncedAt` passes through;
/// `models`/`providers` count the keys of the parsed objects
/// (`Object.keys(parsed.models || {}).length`); `bytes` is the file
/// size, passed in.
pub fn catalog_summary(parsed: &Value, bytes: u64) -> Value {
    let count = |k: &str| parsed.get(k).and_then(Value::as_object).map(|o| o.len()).unwrap_or(0);
    json!({
        "syncedAt": parsed.get("syncedAt").cloned().unwrap_or(Value::Null),
        "models": count("models"),
        "providers": count("providers"),
        "bytes": bytes,
    })
}

/// GET body (`route.js:21`): `{ ...state, catalog }` — the sync state
/// spread with the catalog summary (or null) winning on key collision.
pub fn get_body(state: &Value, catalog: Option<&Value>) -> Value {
    let mut out = state.as_object().cloned().unwrap_or_default();
    out.insert("catalog".into(), catalog.cloned().unwrap_or(Value::Null));
    Value::Object(out)
}

/// POST success body (`route.js:30`).
pub fn post_success_body(result: &Value) -> Value {
    json!({ "success": true, "result": result })
}

/// POST busy body (`route.js:28`): `{ error: getSyncState().lastError ||
/// "sync in progress" }` — the caller supplies the last error ("" when
/// unset, which falls back to "sync in progress").
pub fn post_busy_body(last_error: &str) -> Value {
    let msg = if last_error.is_empty() { "sync in progress" } else { last_error };
    json!({ "error": msg })
}

/// GET handler — stays JS (fs read + sync state).
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler stays JS".to_string())
}

/// POST handler — stays JS (runs the catalog sync).
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler stays JS".to_string())
}
