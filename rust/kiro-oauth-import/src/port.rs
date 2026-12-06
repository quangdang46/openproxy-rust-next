//! Pure validation/branch shaping ported from
//! `src/app/api/oauth/kiro/import/route.js`; the token refresh
//! (`KiroService.refreshToken`, network) and DB write stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// POST validation (`route.js:15-20`): string `refreshToken`
/// (blank strings pass — JS checks type only, then trims at `:31`).
pub fn validate_import_input(body: &Value) -> Result<String, Value> {
    match body.get("refreshToken") {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(json!({"error": "Refresh token is required", "status": 400})),
    }
}

fn truthy_str(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

/// IDC branch (`route.js:23,27-29,34-36`): `isIdc = !!(clientId &&
/// clientSecret)` (JS truthiness); refresh psd + labels.
pub fn resolve_idc_branch(body: &Value) -> Value {
    let is_idc = truthy_str(body.get("clientId")).is_some()
        && truthy_str(body.get("clientSecret")).is_some();
    if is_idc {
        json!({
            "isIdc": true,
            "refreshProviderSpecificData": {
                "clientId": body.get("clientId"),
                "clientSecret": body.get("clientSecret"),
                "region": truthy_str(body.get("region")).unwrap_or_else(|| "us-east-1".to_string()),
                "authMethod": "idc",
            },
            "authMethod": "idc",
            "providerLabel": "Enterprise",
        })
    } else {
        json!({
            "isIdc": false,
            "refreshProviderSpecificData": {},
            "authMethod": "imported",
            "providerLabel": "Imported",
        })
    }
}

/// DB payload shaping (`route.js:38-52`) over caller-supplied
/// tokenData/email. `expiresAtMs` = `now_ms + (expiresIn||3600)*1000`
/// (`:43`); `resolvedProfileArn` (`:36`) rides in psd even when null.
pub fn build_connection_payload(
    body: &Value,
    token_data: &Value,
    email: Option<&Value>,
    branch: &Value,
    now_ms: i64,
) -> Value {
    let is_idc = branch.get("isIdc") == Some(&Value::Bool(true));
    let profile_arn = match body.get("profileArn") {
        Some(v) if !matches!(v, Value::Null | Value::Bool(false)) && v.as_str().is_none_or(|s| !s.is_empty()) => v.clone(),
        _ => token_data.get("profileArn").cloned().unwrap_or(Value::Null),
    };
    let expires_in = token_data
        .get("expiresIn")
        .and_then(Value::as_f64)
        .filter(|x| *x != 0.0)
        .unwrap_or(3600.0);
    let mut psd = Map::new();
    psd.insert("profileArn".into(), profile_arn);
    psd.insert(
        "authMethod".into(),
        branch.get("authMethod").cloned().unwrap_or(Value::Null),
    );
    psd.insert(
        "provider".into(),
        branch.get("providerLabel").cloned().unwrap_or(Value::Null),
    );
    if is_idc {
        psd.insert("clientId".into(), body.get("clientId").cloned().unwrap_or(Value::Null));
        psd.insert("clientSecret".into(), body.get("clientSecret").cloned().unwrap_or(Value::Null));
        psd.insert(
            "region".into(),
            Value::String(truthy_str(body.get("region")).unwrap_or_else(|| "us-east-1".to_string())),
        );
    }
    let refresh = match token_data.get("refreshToken") {
        Some(v) if !matches!(v, Value::Null | Value::Bool(false)) && v.as_str().is_none_or(|s| !s.is_empty()) => v.clone(),
        _ => Value::String(
            body.get("refreshToken").and_then(Value::as_str).unwrap_or_default().trim().to_string(),
        ),
    };
    json!({
        "provider": "kiro",
        "authType": "oauth",
        "accessToken": token_data.get("accessToken").cloned().unwrap_or(Value::Null),
        "refreshToken": refresh,
        "expiresAtMs": now_ms + (expires_in * 1000.0) as i64,
        "email": email.filter(|v| !matches!(v, Value::Null)).cloned().unwrap_or(Value::Null),
        "providerSpecificData": Value::Object(psd),
        "testStatus": "active",
    })
}

/// POST success body (`route.js:54-61`).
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
