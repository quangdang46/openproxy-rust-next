//! Pure cores ported from `cli/src/cli/api/client.js`
//! (`DEFAULT_CONFIG`, `configure` merge, `makeRequest` option /
//! response shaping, token-input joining); HTTP transport,
//! machine-id/secret file IO and the endpoint wrappers stay JS.
//! SHA-256 token derivation itself stays JS (crypto IO boundary);
//! only its input assembly (`raw + salt + secret`, 16 hex chars)
//! is ported here as shaping.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
/// `CLI_TOKEN_HEADER` (`client.js:16`).
pub const CLI_TOKEN_HEADER: &str = "x-9r-cli-token";
/// `CLI_TOKEN_SALT` (`client.js:17`).
pub const CLI_TOKEN_SALT: &str = "9r-cli-auth";
/// `APP_NAME` (`client.js:18`).
pub const APP_NAME: &str = "9router";
/// Request timeout ms (`client.js:165`).
pub const REQUEST_TIMEOUT_MS: i64 = 30_000;

/// `DEFAULT_CONFIG` (`client.js:10-14`).
pub fn default_config() -> Value {
    json!({"host": "localhost", "port": 20128, "protocol": "http:"})
}

/// `configure` (`client.js:75-77`): spread merge — option keys
/// overwrite, unknown keys are kept.
pub fn configure(base: &Value, options: &Value) -> Value {
    let mut out = match base.as_object() { Some(o) => o.clone(), None => serde_json::Map::new() };
    if let Some(o) = options.as_object() {
        for (k, v) in o { out.insert(k.clone(), v.clone()); }
    }
    Value::Object(out)
}

/// Token-derivation input (`client.js:64`):
/// `raw + CLI_TOKEN_SALT + secret` (SHA-256 hex prefix stays JS).
pub fn token_input(raw_machine_id: &str, secret: &str) -> String {
    format!("{raw_machine_id}{CLI_TOKEN_SALT}{secret}")
}

/// Transport module pick (`client.js:92`): `"https:"` -> https.
pub fn is_https(protocol: &str) -> bool {
    protocol == "https:"
}

fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// Which methods carry a JSON body (`client.js:101,174`):
/// body truthy AND method in {POST, PUT, PATCH}.
pub fn has_body(method: &str, body: Option<&Value>) -> bool {
    js_truthy(body) && matches!(method, "POST" | "PUT" | "PATCH")
}

/// Request options shaping (`client.js:94-100`).
pub fn request_options(config: &Value, method: &str, path: &str, token: &str) -> Value {
    json!({
        "hostname": config.get("host").cloned().unwrap_or(Value::Null),
        "port": config.get("port").cloned().unwrap_or(Value::Null),
        "path": path,
        "method": method,
        "headers": {
            "Content-Type": "application/json",
            CLI_TOKEN_HEADER: token,
        },
    })
}

/// Response shaping (`client.js:118-133`): status >= 400 or a
/// truthy `error` field -> failure `parsed.error || HTTP <n>`;
/// else success with the parsed body.
pub fn shape_response(status_code: i64, parsed: &Value) -> Value {
    let err = parsed.get("error").filter(|e| js_truthy(Some(e)));
    if status_code >= 400 || err.is_some() {
        let error = match err {
            Some(other) => other.clone(),
            None => json!(format!("HTTP {status_code}")),
        };
        json!({"success": false, "error": error, "statusCode": status_code})
    } else {
        json!({"success": true, "data": parsed, "statusCode": status_code})
    }
}

/// Parse-failure verdict (`client.js:135-140`).
pub fn parse_error_body(message: &str) -> Value {
    json!({"success": false, "error": format!("Failed to parse response: {message}")})
}

/// Network-error verdict (`client.js:144-148`).
pub fn network_error_body(message: &str) -> Value {
    json!({"success": false, "error": format!("Network error: {message}")})
}

/// Timeout verdict (`client.js:151-155`).
pub fn timeout_body() -> Value {
    json!({"success": false, "error": "Request timeout"})
}

/// Endpoint wrapper stubs — HTTP IO; stay JS (names preserved).
pub fn get_providers() -> Result<Value, String> { Err("js_only: getProviders stays in JS (HTTP IO)".to_string()) }
pub fn get_provider_by_id(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: getProviderById stays in JS (HTTP IO)".to_string()) }
pub fn test_provider(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: testProvider stays in JS (HTTP IO)".to_string()) }
pub fn delete_provider(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: deleteProvider stays in JS (HTTP IO)".to_string()) }
pub fn get_provider_models(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: getProviderModels stays in JS (HTTP IO)".to_string()) }
pub fn update_connection(id: Value, data: Value) -> Result<Value, String> { let _ = (&id, &data); Err("js_only: updateConnection stays in JS (HTTP IO)".to_string()) }
pub fn get_oauth_auth_url(provider: Value) -> Result<Value, String> { let _ = &provider; Err("js_only: getOAuthAuthUrl stays in JS (HTTP IO)".to_string()) }
pub fn exchange_oauth_code(provider: Value, data: Value) -> Result<Value, String> { let _ = (&provider, &data); Err("js_only: exchangeOAuthCode stays in JS (HTTP IO)".to_string()) }
pub fn get_oauth_device_code(provider: Value) -> Result<Value, String> { let _ = &provider; Err("js_only: getOAuthDeviceCode stays in JS (HTTP IO)".to_string()) }
pub fn poll_oauth_token(provider: Value, data: Value) -> Result<Value, String> { let _ = (&provider, &data); Err("js_only: pollOAuthToken stays in JS (HTTP IO)".to_string()) }
pub fn create_api_key_provider(data: Value) -> Result<Value, String> { let _ = &data; Err("js_only: createApiKeyProvider stays in JS (HTTP IO)".to_string()) }
pub fn get_api_keys() -> Result<Value, String> { Err("js_only: getApiKeys stays in JS (HTTP IO)".to_string()) }
pub fn create_api_key(name: Value) -> Result<Value, String> { let _ = &name; Err("js_only: createApiKey stays in JS (HTTP IO)".to_string()) }
pub fn delete_api_key(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: deleteApiKey stays in JS (HTTP IO)".to_string()) }
pub fn get_combos() -> Result<Value, String> { Err("js_only: getCombos stays in JS (HTTP IO)".to_string()) }
pub fn get_combo_by_id(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: getComboById stays in JS (HTTP IO)".to_string()) }
pub fn create_combo(data: Value) -> Result<Value, String> { let _ = &data; Err("js_only: createCombo stays in JS (HTTP IO)".to_string()) }
pub fn update_combo(id: Value, data: Value) -> Result<Value, String> { let _ = (&id, &data); Err("js_only: updateCombo stays in JS (HTTP IO)".to_string()) }
pub fn delete_combo(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: deleteCombo stays in JS (HTTP IO)".to_string()) }
pub fn get_cli_tool_settings(tool: Value, profile: Value) -> Result<Value, String> { let _ = (&tool, &profile); Err("js_only: getCliToolSettings stays in JS (HTTP IO)".to_string()) }
pub fn apply_cli_tool_settings(tool: Value, body: Value) -> Result<Value, String> { let _ = (&tool, &body); Err("js_only: applyCliToolSettings stays in JS (HTTP IO)".to_string()) }
pub fn reset_cli_tool_settings(tool: Value, profile: Value) -> Result<Value, String> { let _ = (&tool, &profile); Err("js_only: resetCliToolSettings stays in JS (HTTP IO)".to_string()) }
pub fn list_hermes_profiles() -> Result<Value, String> { Err("js_only: listHermesProfiles stays in JS (HTTP IO)".to_string()) }
pub fn get_settings() -> Result<Value, String> { Err("js_only: getSettings stays in JS (HTTP IO)".to_string()) }
pub fn update_settings(data: Value) -> Result<Value, String> { let _ = &data; Err("js_only: updateSettings stays in JS (HTTP IO)".to_string()) }
pub fn reset_password() -> Result<Value, String> { Err("js_only: resetPassword stays in JS (HTTP IO)".to_string()) }
pub fn get_models() -> Result<Value, String> { Err("js_only: getModels stays in JS (HTTP IO)".to_string()) }
pub fn get_available_models() -> Result<Value, String> { Err("js_only: getAvailableModels stays in JS (HTTP IO)".to_string()) }
pub fn get_provider_nodes() -> Result<Value, String> { Err("js_only: getProviderNodes stays in JS (HTTP IO)".to_string()) }
pub fn create_provider_node(data: Value) -> Result<Value, String> { let _ = &data; Err("js_only: createProviderNode stays in JS (HTTP IO)".to_string()) }
pub fn update_provider_node(id: Value, data: Value) -> Result<Value, String> { let _ = (&id, &data); Err("js_only: updateProviderNode stays in JS (HTTP IO)".to_string()) }
pub fn delete_provider_node(id: Value) -> Result<Value, String> { let _ = &id; Err("js_only: deleteProviderNode stays in JS (HTTP IO)".to_string()) }
pub fn validate_provider_node(data: Value) -> Result<Value, String> { let _ = &data; Err("js_only: validateProviderNode stays in JS (HTTP IO)".to_string()) }
pub fn get_tunnel_status() -> Result<Value, String> { Err("js_only: getTunnelStatus stays in JS (HTTP IO)".to_string()) }
pub fn enable_tunnel() -> Result<Value, String> { Err("js_only: enableTunnel stays in JS (HTTP IO)".to_string()) }
pub fn disable_tunnel() -> Result<Value, String> { Err("js_only: disableTunnel stays in JS (HTTP IO)".to_string()) }
