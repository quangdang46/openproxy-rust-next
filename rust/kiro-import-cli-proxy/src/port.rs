//! Pure input shaping ported from
//! `src/app/api/oauth/kiro/import-cli-proxy/route.js` (rawAuth
//! selection, DB payload, success body); the auth normalization
//! (`normalizeKiroExternalIdpAuth`, already ported in
//! `rust/kiro-external-idp`) and DB write stay JS/caller-supplied.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `body?.cliProxyAuth ?? body?.auth ?? body?.json ?? body`
/// (`route.js:12`): first non-null/undefined, else the body itself.
pub fn select_raw_auth(body: &Value) -> Value {
    for key in ["cliProxyAuth", "auth", "json"] {
        match body.get(key) {
            None | Some(Value::Null) => continue,
            Some(v) => return v.clone(),
        }
    }
    body.clone()
}

/// DB payload shaping (`route.js:15-24`) over the normalized
/// auth (caller computed `normalizeKiroExternalIdpAuth`).
pub fn build_connection_payload(token_data: &Value) -> Value {
    json!({
        "provider": "kiro",
        "authType": "oauth",
        "accessToken": token_data.get("accessToken").cloned().unwrap_or(Value::Null),
        "refreshToken": token_data.get("refreshToken").cloned().unwrap_or(Value::Null),
        "expiresAt": token_data.get("expiresAt").cloned().unwrap_or(Value::Null),
        "email": token_data.get("email")
            .filter(|v| !matches!(v, Value::Null))
            .cloned()
            .unwrap_or(Value::Null),
        "providerSpecificData": token_data.get("providerSpecificData").cloned().unwrap_or(Value::Null),
        "testStatus": "active",
    })
}

/// POST success body (`route.js:26-33`).
pub fn success_body(connection: &Value) -> Value {
    json!({"success": true, "connection": {
        "id": connection.get("id").cloned().unwrap_or(Value::Null),
        "provider": connection.get("provider").cloned().unwrap_or(Value::Null),
        "email": connection.get("email").cloned().unwrap_or(Value::Null),
    }})
}

/// POST handler — DB IO (normalization delegated); stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}
