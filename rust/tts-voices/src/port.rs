//! Pure helper ported from `src/app/api/media-providers/tts/voices/route.js`
//! (query defaults + status selection); the `listTtsVoices` IO and the
//! `NextResponse` construction stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Query parsing (`route.js:10-12`): `provider` falls back to
/// `"edge-tts"` when missing/empty; `lang`/`apiKey` pass through
/// (`null` when absent).
pub fn parse_query(request: &Value) -> (String, Option<String>, Option<String>) {
    let params = request.get("searchParams");
    let get = |k: &str| params.and_then(|p| p.get(k)).and_then(Value::as_str);
    let provider = get("provider").filter(|s| !s.is_empty()).unwrap_or("edge-tts").to_string();
    (provider, get("lang").map(str::to_string), get("apiKey").map(str::to_string))
}

/// Status selection (`route.js:13`): `400` when the payload carries a
/// truthy `error`, else `200`.
pub fn status_for(data: &Value) -> u16 {
    match data.get("error") {
        None | Some(Value::Null) | Some(Value::Bool(false)) => 200,
        Some(Value::Number(n)) => {
            if n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()) {
                400
            } else {
                200
            }
        }
        Some(Value::String(s)) if s.is_empty() => 200,
        Some(_) => 400,
    }
}

/// Error body (`route.js:15`): `{ error: err.message || "Failed to fetch voices" }`.
pub fn error_body(message: &str) -> Value {
    let msg = if message.is_empty() { "Failed to fetch voices" } else { message };
    json!({ "error": msg })
}

/// GET handler — stays JS (provider IO + NextResponse).
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler stays JS".to_string())
}
