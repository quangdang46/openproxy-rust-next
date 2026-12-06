//! Pure validation/response shaping ported from
//! `src/app/api/oauth/kiro/api-key/route.js`; the key validation
//! (`KiroService.validateApiKey`, network) and DB write stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// POST validation (`route.js:15-20`): string, non-blank after trim.
pub fn validate_api_key_input(body: &Value) -> Result<String, Value> {
    match body.get("apiKey") {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s.clone()),
        _ => Err(json!({"error": "API key is required", "status": 400})),
    }
}

/// `region || "us-east-1"` (`route.js:27`).
pub fn resolve_region(body: &Value) -> String {
    match body.get("region") {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        _ => "us-east-1".to_string(),
    }
}

/// DB payload shaping (`route.js:35-49`) over the validated
/// credential + extracted email (caller-supplied): profileArn rides
/// in psd only when truthy (`:43`); `expiresAtMs` is the
/// `now_ms + 365d` horizon (`:40`).
pub fn build_connection_payload(credential: &Value, email: Option<&Value>, now_ms: i64) -> Value {
    let mut psd = serde_json::Map::new();
    if let Some(arn) = credential.get("profileArn") {
        if !matches!(arn, Value::Null | Value::Bool(false)) && arn.as_str().is_none_or(|s| !s.is_empty()) {
            psd.insert("profileArn".into(), arn.clone());
        }
    }
    psd.insert(
        "region".into(),
        credential.get("region").cloned().unwrap_or(Value::Null),
    );
    psd.insert("authMethod".into(), json!("api_key"));
    psd.insert("provider".into(), json!("API Key"));
    json!({
        "provider": "kiro",
        "authType": "api_key",
        "accessToken": credential.get("accessToken").cloned().unwrap_or(Value::Null),
        "refreshToken": Value::Null,
        "expiresAtMs": now_ms + 365 * 24 * 60 * 60 * 1000,
        "email": email.filter(|v| !matches!(v, Value::Null)).cloned().unwrap_or(Value::Null),
        "providerSpecificData": Value::Object(psd),
        "testStatus": "active",
    })
}

/// POST success body (`route.js:51-58`).
pub fn success_body(connection: &Value) -> Value {
    json!({"success": true, "connection": {
        "id": connection.get("id").cloned().unwrap_or(Value::Null),
        "provider": connection.get("provider").cloned().unwrap_or(Value::Null),
        "email": connection.get("email").cloned().unwrap_or(Value::Null),
    }})
}

/// POST handler — network/DB IO; stays JS.
pub async fn post(request: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &stdout);
    Err("js_only: POST route handler (network/DB IO) stays JS".to_string())
}
