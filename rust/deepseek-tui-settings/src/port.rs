//! Pure helpers ported from
//! `src/app/api/cli-tools/deepseek-tui-settings/route.js`
//! (`has9RouterConfig`, `build9RouterConfig`); handlers stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `has9RouterConfig(config)` — provider is `openai` with a local
/// `base_url` (`localhost|127.0.0.1|0.0.0.0`).
pub fn has_9_router_config(config: &Value) -> bool {
    if config.get("provider") != Some(&Value::String("openai".into())) {
        return false;
    }
    let Some(url) = config
        .get("providers.openai")
        .and_then(|s| s.get("base_url"))
        .and_then(Value::as_str)
    else {
        return false;
    };
    url.contains("localhost") || url.contains("127.0.0.1") || url.contains("0.0.0.0")
}

/// `build9RouterConfig(baseUrl, apiKey, model)` — TOML template
/// with `/v1` normalisation, reproduced byte-for-byte.
pub fn build_9_router_config(base_url: &str, api_key: &str, model: &str) -> String {
    let normalized = if base_url.ends_with("/v1") {
        base_url.to_string()
    } else {
        format!("{base_url}/v1")
    };
    format!(
        "provider = \"openai\"\n\n[providers.openai]\nbase_url = \"{normalized}\"\napi_key = \"{api_key}\"\nmodel = \"{model}\"\n"
    )
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (fs/exec IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs/exec IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
