//! Pure helpers ported from
//! `src/app/api/cli-tools/cowork-settings/route.js`
//! (`buildLocalBridgeEntries`, `buildCustomEntries`, the
//! `has9Router` check); GET/POST/DELETE handlers (fs/exec IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `APP_PORT = UPDATER_CONFIG.appPort` (`config.js:32` → 20128).
pub const APP_PORT: u32 = 20128;

/// `PROVIDER = "gateway"` (`route.js:30`).
pub const PROVIDER: &str = "gateway";

/// The one local stdio plugin (`coworkPlugins.js:26-37`).
pub const LOCAL_STDIO_PLUGINS: &[(&str, &[&str])] = &[(
    "browsermcp",
    &[
        "browser_navigate",
        "browser_snapshot",
        "browser_click",
        "browser_type",
        "browser_screenshot",
        "browser_get_console_logs",
        "browser_wait",
        "browser_press_key",
        "browser_go_back",
        "browser_go_forward",
    ],
)];

/// `buildLocalBridgeEntries(localPluginNames)` (`route.js:156`):
/// unknown/non-array names are skipped; a `toolPolicy` allow map
/// (bare + `{name}-`-prefixed tool names) is added when the
/// definition declares tools.
pub fn build_local_bridge_entries(local_plugin_names: &Value) -> Value {
    let names = match local_plugin_names.as_array() {
        Some(a) => a,
        None => return json!([]),
    };
    let mut out = Vec::new();
    for n in names {
        let Some(name) = n.as_str() else { continue };
        let Some(&(def_name, tools)) = LOCAL_STDIO_PLUGINS.iter().find(|(d, _)| *d == name) else {
            continue;
        };
        let mut entry = json!({
            "name": def_name,
            "url": format!("http://localhost:{APP_PORT}/api/mcp/{def_name}/sse"),
            "transport": "sse",
        });
        if !tools.is_empty() {
            let mut policy = serde_json::Map::new();
            for t in tools {
                policy.insert((*t).to_string(), json!("allow"));
                policy.insert(format!("{def_name}-{t}"), json!("allow"));
            }
            entry["toolPolicy"] = Value::Object(policy);
        }
        out.push(entry);
    }
    Value::Array(out)
}

/// `buildCustomEntries(customPlugins)` (`route.js:182`): entries
/// without both `name` and `url` are skipped; `transport` defaults
/// to `"sse"`; result entries are marked `custom: true`.
pub fn build_custom_entries(custom_plugins: &Value) -> Value {
    let Some(arr) = custom_plugins.as_array() else {
        return json!([]);
    };
    let mut out = Vec::new();
    for p in arr {
        let name = p.get("name").and_then(Value::as_str);
        let url = p.get("url").and_then(Value::as_str);
        if name.is_none() || url.is_none() {
            continue;
        }
        let transport = p
            .get("transport")
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty())
            .unwrap_or("sse");
        out.push(json!({
            "name": name.unwrap(),
            "url": url.unwrap(),
            "transport": transport,
            "custom": true,
        }));
    }
    Value::Array(out)
}

/// `has9Router = !!(config?.inferenceProvider === PROVIDER && baseUrl)`
/// (`route.js:261`).
pub fn has_9_router(config: &Value) -> bool {
    config.get("inferenceProvider") == Some(&Value::String(PROVIDER.into()))
        && config
            .get("inferenceGatewayBaseUrl")
            .is_some_and(|v| match v {
                Value::Null => false,
                Value::Bool(b) => *b,
                Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
                Value::String(s) => !s.is_empty(),
                _ => true,
            })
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
