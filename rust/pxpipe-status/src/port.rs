//! Pure core ported from `src/app/api/pxpipe/status/route.js`
//! (settings overlay); status probing stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `{...status, enabled: !!settings.pxpipeEnabled,
/// autoInstall: !!settings.pxpipeAutoInstall,
/// minChars, timeoutMs}` (`route.js:11`).
pub fn overlay_settings(status: &Value, settings: &Value) -> Value {
    let mut out = match status.as_object() {
        Some(o) => o.clone(),
        None => Map::new(),
    };
    let flag = |k: &str| {
        matches!(settings.get(k), Some(Value::Bool(true)))
    };
    out.insert("enabled".to_string(), json!(flag("pxpipeEnabled")));
    out.insert("autoInstall".to_string(), json!(flag("pxpipeAutoInstall")));
    for key in ["minChars", "timeoutMs"] {
        let renamed = match key {
            "minChars" => "pxpipeMinChars",
            _ => "pxpipeTimeoutMs",
        };
        let v = settings.get(renamed).cloned().unwrap_or(Value::Null);
        out.insert(key.to_string(), v);
    }
    Value::Object(out)
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (probe IO) stays JS".to_string())
}
