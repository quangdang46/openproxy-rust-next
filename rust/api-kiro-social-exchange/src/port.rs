//! Pure cores ported from
//! `src/app/api/oauth/kiro/social-exchange/route.js` (input
//! validation, DB payload shaping, success body); token exchange
//! and DB IO stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// POST validation (`route.js:15-27`): `code`+`codeVerifier`
/// required, then `provider` ∈ {google, github} (strict includes).
pub fn validate_exchange_input(body: &Value) -> Result<Value, Value> {
    if !truthy(body.get("code")) || !truthy(body.get("codeVerifier")) {
        return Err(json!({"error": "Missing required fields", "status": 400}));
    }
    let provider = body.get("provider").and_then(Value::as_str).unwrap_or_default();
    if provider != "google" && provider != "github" {
        return Err(json!({"error": "Invalid provider", "status": 400}));
    }
    Ok(json!({"code": body.get("code").cloned().unwrap_or(Value::Null),
              "codeVerifier": body.get("codeVerifier").cloned().unwrap_or(Value::Null),
              "provider": provider}))
}

/// DB payload (`route.js:37-50`): `authMethod` is the raw provider,
/// `provider` label is capitalised-first (`charAt(0).toUpperCase() +
/// slice(1)`). `expiresAtMs` stands in for the `Date.now()` math.
pub fn build_connection_payload(token_data: &Value, provider: &str, email: Option<&str>, expires_at_ms: i64) -> Value {
    let cap = {
        let mut chars = provider.chars();
        match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    };
    json!({
        "provider": "kiro",
        "authType": "oauth",
        "accessToken": token_data.get("accessToken").cloned().unwrap_or(Value::Null),
        "refreshToken": token_data.get("refreshToken").cloned().unwrap_or(Value::Null),
        "expiresAtMs": expires_at_ms,
        "email": email.map(|e| json!(e)).unwrap_or(Value::Null),
        "providerSpecificData": {
            "profileArn": token_data.get("profileArn").cloned().unwrap_or(Value::Null),
            "authMethod": provider,
            "provider": cap,
        },
        "testStatus": "active",
    })
}

/// Success body (`route.js:53-61`).
pub fn success_body(connection: &Value) -> Value {
    json!({"success": true, "connection": {
        "id": connection.get("id").cloned().unwrap_or(Value::Null),
        "provider": connection.get("provider").cloned().unwrap_or(Value::Null),
        "email": connection.get("email").cloned().unwrap_or(Value::Null),
    }})
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (token exchange + DB IO) stays JS".to_string())
}
