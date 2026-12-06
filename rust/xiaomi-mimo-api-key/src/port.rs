//! Pure validation/dedup/payload shaping ported from
//! `src/app/api/oauth/xiaomi-mimo/api-key/route.js`; the models
//! validation fetch and DB read/write stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) | Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn first_truthy<'a>(obj: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().filter_map(|k| obj.get(*k)).find(|v| js_truthy(Some(v)))
}

/// POST validation (`route.js:15-30`): trimmed string key,
/// session-only when no key but a passToken; `sk-` prefix rule.
pub fn validate_api_key_input(body: &Value) -> Result<Value, Value> {
    let key = match body.get("apiKey") {
        Some(Value::String(s)) => s.trim().to_string(),
        _ => String::new(),
    };
    let session_only = key.is_empty() && js_truthy(body.get("mimoPassToken"));
    if key.is_empty() && !js_truthy(body.get("mimoPassToken")) {
        return Err(json!({"error": "API key is required", "status": 400}));
    }
    if !key.is_empty() && !key.starts_with("sk-") {
        return Err(json!({"error": "Invalid key format — expected sk- prefix", "status": 400}));
    }
    let base = first_truthy(body, &["baseUrl"]).and_then(Value::as_str);
    // (baseUrl || default).replace(/\/+$/, "") (:32) — all trailing slashes
    let effective = match base {
        Some(b) => b.trim_end_matches('/').to_string(),
        None => "https://api.xiaomimimo.com/v1".to_string(),
    };
    let norm_region = match body.get("region") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    };
    Ok(json!({
        "key": key, "sessionOnly": session_only,
        "effectiveBaseUrl": effective, "normRegion": norm_region,
    }))
}

/// Dedup predicate (`route.js:65-72`) over an explicit connection list.
pub fn find_existing(
    connections: &[Value],
    uid: Option<&Value>,
    key: &str,
    session_only: bool,
    mimo_user_id: Option<&Value>,
    norm_region: Option<&str>,
) -> Option<Value> {
    connections
        .iter()
        .find(|c| {
            if c.get("provider") != Some(&Value::String("xiaomi-mimo".into())) {
                return false;
            }
            let uid_match = js_truthy(uid)
                && c.get("email") == Some(&Value::String(format!("{}@xiaomi", uid.and_then(Value::as_str).unwrap_or_default())));
            let key_match = !key.is_empty() && c.get("accessToken").and_then(Value::as_str) == Some(key);
            let session_match = session_only
                && js_truthy(mimo_user_id)
                && c.get("providerSpecificData").and_then(|p| p.get("mimoUserId")) == mimo_user_id
                && norm_region.is_none_or(|nr| {
                    let existing = c
                        .get("providerSpecificData")
                        .and_then(|p| p.get("region"))
                        .and_then(Value::as_str)
                        .unwrap_or("cn");
                    existing == nr
                });
            uid_match || key_match || session_match
        })
        .cloned()
}

/// Create payload (`route.js:105-130`) minus the DB write;
/// `expiresAtMs` is `now_ms + 365d` (`:114`).
pub fn build_create_payload(body: &Value, validated: &Value, model_count: i64, now_ms: i64) -> Value {
    let key = validated.get("key").and_then(Value::as_str).unwrap_or_default();
    let session_only = validated.get("sessionOnly") == Some(&Value::Bool(true));
    let effective_base_url = validated.get("effectiveBaseUrl").cloned().unwrap_or(Value::Null);
    let norm_region = validated.get("normRegion").and_then(Value::as_str);
    let uid = body.get("uid").filter(|v| js_truthy(Some(v))).cloned();
    let is_empty_key = key.is_empty();
    let mut psd = Map::new();
    psd.insert("uid".into(), uid.clone().unwrap_or(Value::Null));
    psd.insert("baseUrl".into(), effective_base_url);
    psd.insert("authMethod".into(), json!(if session_only { "session" } else { "api_key" }));
    psd.insert("provider".into(), json!(if session_only { "Session Login" } else { "API Key" }));
    psd.insert("region".into(), Value::String(norm_region.unwrap_or("cn").to_string()));
    psd.insert("modelCount".into(), json!(model_count));
    for f in ["mimoPassToken", "mimoUserId", "mimoCUserId"] {
        psd.insert(
            f.into(),
            body.get(f).filter(|v| js_truthy(Some(v))).cloned().unwrap_or(Value::Null),
        );
    }
    let email = match &uid {
        Some(Value::String(s)) if !s.is_empty() => Value::String(format!("{s}@xiaomi")),
        Some(other) => Value::String(format!("{other}@xiaomi")),
        None => Value::Null,
    };
    let display_name = match &uid {
        Some(Value::String(s)) if !s.is_empty() => {
            format!("Xiaomi {s}{}", if session_only { " (Session)" } else { "" })
        }
        _ => "Xiaomi MiMo".to_string(),
    };
    let test_status = if validated.get("validated") == Some(&Value::Bool(true)) {
        "active"
    } else if session_only {
        "active"
    } else {
        "untested"
    };
    json!({
        "provider": "xiaomi-mimo",
        "authType": if session_only { "oauth" } else { "api_key" },
        "accessToken": if is_empty_key { Value::Null } else { Value::String(key.to_string()) },
        "refreshToken": Value::Null,
        "expiresAtMs": now_ms + 365 * 24 * 60 * 60 * 1000,
        "email": email,
        "displayName": display_name,
        "providerSpecificData": Value::Object(psd),
        "testStatus": test_status,
    })
}

/// Update payload (`route.js:75-90`) over the existing connection.
pub fn build_update_payload(
    body: &Value,
    existing: &Value,
    validated: &Value,
    model_count: i64,
) -> Value {
    let key = validated.get("key").and_then(Value::as_str).unwrap_or_default();
    let session_only = validated.get("sessionOnly") == Some(&Value::Bool(true));
    let effective_base_url = validated.get("effectiveBaseUrl").cloned().unwrap_or(Value::Null);
    let norm_region = validated.get("normRegion").and_then(Value::as_str);
    let existing_psd = existing.get("providerSpecificData").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut psd = existing_psd.clone();
    let uid = match body.get("uid").filter(|v| js_truthy(Some(v))) {
        Some(v) => v.clone(),
        None => existing_psd.get("uid").cloned().unwrap_or(Value::Null),
    };
    psd.insert("uid".into(), uid);
    let base_url = if !key.is_empty() {
        effective_base_url
    } else {
        existing_psd.get("baseUrl").cloned().unwrap_or(effective_base_url)
    };
    psd.insert("baseUrl".into(), base_url);
    let region = norm_region
        .map(|s| Value::String(s.to_string()))
        .or_else(|| existing_psd.get("region").cloned())
        .unwrap_or_else(|| Value::String("cn".to_string()));
    psd.insert("region".into(), region);
    let auth_method = if session_only {
        Value::String("session".to_string())
    } else {
        existing_psd.get("authMethod").cloned().unwrap_or_else(|| Value::String("api_key".to_string()))
    };
    psd.insert("authMethod".into(), auth_method);
    for f in ["mimoPassToken", "mimoUserId", "mimoCUserId"] {
        let v = body.get(f).filter(|v| js_truthy(Some(v))).cloned()
            .or_else(|| existing_psd.get(f).cloned())
            .unwrap_or(Value::Null);
        psd.insert(f.into(), v);
    }
    psd.insert("modelCount".into(), json!(model_count));
    let access_token = if !key.is_empty() {
        Value::String(key.to_string())
    } else {
        existing.get("accessToken").cloned().unwrap_or(Value::Null)
    };
    json!({
        "accessToken": access_token,
        "providerSpecificData": Value::Object(psd),
        "testStatus": if validated.get("validated") == Some(&Value::Bool(true)) {
            Value::String("active".to_string())
        } else {
            existing.get("testStatus").cloned().unwrap_or(Value::Null)
        },
    })
}

/// Success bodies (`route.js:91-102,132-142`).
pub fn updated_body(existing: &Value, validated: bool, model_count: i64) -> Value {
    json!({"success": true, "validated": validated, "modelCount": model_count, "updated": true, "connection": {
        "id": existing.get("id").cloned().unwrap_or(Value::Null),
        "provider": existing.get("provider").cloned().unwrap_or(Value::Null),
        "email": existing.get("email").cloned().unwrap_or(Value::Null),
        "displayName": existing.get("displayName").cloned().unwrap_or(Value::Null),
    }})
}

pub fn created_body(connection: &Value, validated: bool, model_count: i64) -> Value {
    json!({"success": true, "validated": validated, "modelCount": model_count, "connection": {
        "id": connection.get("id").cloned().unwrap_or(Value::Null),
        "provider": connection.get("provider").cloned().unwrap_or(Value::Null),
        "email": connection.get("email").cloned().unwrap_or(Value::Null),
        "displayName": connection.get("displayName").cloned().unwrap_or(Value::Null),
    }})
}

/// POST handler — network/DB IO; stays JS.
pub async fn post(request: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &stdout);
    Err("js_only: POST route handler (network/DB IO) stays JS".to_string())
}
