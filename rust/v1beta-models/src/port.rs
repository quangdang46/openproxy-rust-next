//! Pure helper ported from `src/app/api/v1beta/models/route.js`
//! (`addModel`); OPTIONS/GET handlers stay JS (the
//! `PROVIDER_MODELS` table stays JS-side).

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Inserts a Gemini-format model entry if `name` is unseen
/// (`route.js:25`): token limits are fixed at 128000/8192 and
/// `methods` defaults to `["generateContent"]`.
pub fn add_model(
    models: &mut Value,
    seen: &mut Vec<String>,
    name: &str,
    display_name: &str,
    description: &str,
    methods: Option<Vec<String>>,
) {
    if seen.iter().any(|s| s == name) {
        return;
    }
    seen.push(name.to_string());
    let methods = methods.unwrap_or_else(|| vec!["generateContent".to_string()]);
    let Some(arr) = models.as_array_mut() else { return };
    arr.push(json!({
            "name": name,
            "displayName": display_name,
            "description": description,
            "supportedGenerationMethods": methods,
            "inputTokenLimit": 128000,
            "outputTokenLimit": 8192,
        }));
}

/// OPTIONS handler — stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// GET handler — stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler stays JS".to_string())
}
