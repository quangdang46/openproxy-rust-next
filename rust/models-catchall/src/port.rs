//! Pure routing/response shaping ported from
//! `src/app/api/v1/models/[...model]/route.js`; the catalog/key
//! access IO (`buildModelsList`, `filterModelsListForKey`) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `KIND_SLUG_MAP` (`route.js:5-12`).
pub const KIND_SLUG_MAP: &[(&str, &[&str])] = &[
    ("image", &["image"]),
    ("tts", &["tts"]),
    ("stt", &["stt"]),
    ("embedding", &["embedding"]),
    ("image-to-text", &["imageToText"]),
    ("web", &["webSearch", "webFetch"]),
];

fn js_truthy_str(s: &str) -> bool {
    !s.is_empty()
}

/// `Array.isArray(model) ? model : [model]`, `filter(Boolean)`,
/// `join("/")` (`route.js:44-45`). A non-array string segment is the
/// single path element.
pub fn join_identifier(segments: &Value) -> String {
    let parts: Vec<String> = match segments {
        Value::Array(items) => items
            .iter()
            .filter_map(|v| match v {
                Value::String(s) if js_truthy_str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        Value::String(s) if js_truthy_str(s) => vec![s.clone()],
        _ => Vec::new(),
    };
    parts.join("/")
}

/// `path.length === 1 ? KIND_SLUG_MAP[identifier] : null`
/// (`route.js:46`). `segments` is the raw catch-all param (string or
/// array); the JS length test is on the unfiltered array.
pub fn kind_filter(segments: &Value, identifier: &str) -> Option<Vec<String>> {
    let len1 = match segments {
        Value::Array(items) => items.len() == 1,
        _ => true,
    };
    if !len1 {
        return None;
    }
    KIND_SLUG_MAP
        .iter()
        .find(|(slug, _)| *slug == identifier)
        .map(|(_, kinds)| kinds.iter().map(|k| k.to_string()).collect())
}

/// GET single-model 404 body (`route.js:60-69`).
pub fn model_not_found_body(identifier: &str) -> Value {
    json!({"error": {
        "message": format!("The model '{identifier}' does not exist or you do not have access to it."),
        "type": "invalid_request_error",
        "code": "model_not_found",
    }})
}

/// GET kind-list body `{object: "list", data}` (`route.js:51`).
pub fn models_list_body(data: &[Value]) -> Value {
    json!({"object": "list", "data": data})
}

/// GET handler — catalog/key-access IO; stays JS.
pub async fn get(request: Value, arg1: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &arg1, &stdout);
    Err("js_only: GET route handler (catalog IO) stays JS".to_string())
}

/// OPTIONS handler — bare CORS `Response`; stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler (Response) stays JS".to_string())
}
