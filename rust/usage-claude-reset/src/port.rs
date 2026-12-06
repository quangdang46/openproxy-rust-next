//! Pure cores ported from
//! `src/app/api/usage/[connectionId]/claude-reset/route.js`
//! (connection guard, proxy-options shaping, result→response
//! mapping); DB, credential refresh and the upstream grant
//! consume stay JS.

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

fn get_str<'a>(obj: &'a Value, key: &str) -> Option<&'a str> {
    obj.get(key).and_then(Value::as_str)
}

/// Connection guard (`route.js:16-19`): `Ok(provider)` when the
/// connection may consume a grant, `Err((status, body))` otherwise.
/// `connection` is the already-loaded DB row (null = not found).
pub fn connection_guard(connection: &Value) -> Result<String, (u16, Value)> {
    if connection.is_null() || !connection.is_object() {
        return Err((404, json!({"error": "Connection not found"})));
    }
    if get_str(connection, "provider") != Some("claude") || get_str(connection, "authType") != Some("oauth") {
        return Err((400, json!({"error": "Limit reset is only available for Claude OAuth connections."})));
    }
    Ok(get_str(connection, "provider").unwrap_or_default().to_string())
}

/// `proxyOptions` shaping (`route.js:22-28`):
/// `enabled === true`, string fields `|| ""`, `strictProxy` false.
pub fn proxy_options(proxy_config: &Value) -> Value {
    let s = |k: &str| -> &str { get_str(proxy_config, k).unwrap_or("") };
    json!({
        "connectionProxyEnabled": proxy_config.get("connectionProxyEnabled") == Some(&Value::Bool(true)),
        "connectionProxyUrl": s("connectionProxyUrl"),
        "connectionNoProxy": s("connectionNoProxy"),
        "vercelRelayUrl": s("vercelRelayUrl"),
        "strictProxy": false,
    })
}

/// Result→response mapping (`route.js:33-35`): ok passes through;
/// 4xx status keeps, else 409; message falls back to
/// `Reset not applied: {reason || result || "unknown"}`.
pub fn consume_response(result: &Value) -> (u16, Value) {
    if truthy(result.get("ok")) {
        return (200, result.clone());
    }
    let status = result.get("status").and_then(Value::as_i64).unwrap_or(0);
    let status = if (400..500).contains(&status) { status as u16 } else { 409 };
    let message = get_str(result, "message").filter(|m| !m.is_empty()).map(str::to_string)
        .or_else(|| {
            let r = get_str(result, "reason").filter(|s| !s.is_empty())
                .or_else(|| get_str(result, "result").filter(|s| !s.is_empty()))
                .unwrap_or("unknown");
            Some(format!("Reset not applied: {r}"))
        }).unwrap();
    let mut body = match result.as_object() { Some(o) => o.clone(), None => serde_json::Map::new() };
    body.insert("message".to_string(), json!(message));
    (status, Value::Object(body))
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value, arg1: Value) -> Result<Value, String> {
    let _ = (&request, &arg1);
    Err("js_only: POST route handler (DB + grant IO) stays JS".to_string())
}
