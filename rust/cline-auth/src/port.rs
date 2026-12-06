//! The Rust port of `open-sse/shared/clineAuth.js`.

#![forbid(unsafe_code)]

use serde_json::Value;
use std::sync::LazyLock;

fn as_js_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(_) => {
            js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u).to_string())
        }
        _ => None,
    }
}

static RE_WORKOS_JWT: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+").unwrap());

/// Port of `getClineAccessToken` (`open-sse/shared/clineAuth.js:5`).
pub fn get_cline_access_token(token: Value) -> Result<Value, String> {
    // JS: typeof token !== "string" → ""
    let Some(s) = as_js_string(&token) else {
        return Ok(Value::String(String::new()));
    };
    let trimmed = s.trim().to_string();
    if trimmed.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if trimmed.to_lowercase().starts_with("workos:") {
        return Ok(Value::String(trimmed));
    }
    if RE_WORKOS_JWT.is_match(&trimmed) {
        return Ok(Value::String(format!("workos:{trimmed}")));
    }
    Ok(Value::String(trimmed))
}

/// Port of `getClineAuthorizationHeader` (`open-sse/shared/clineAuth.js:19`).
pub fn get_cline_authorization_header(token: Value) -> Result<Value, String> {
    let access = get_cline_access_token(token)?;
    let s = access.as_str().unwrap_or("");
    if s.is_empty() {
        Ok(Value::String(String::new()))
    } else {
        Ok(Value::String(format!("Bearer {s}")))
    }
}
