//! Pure input shaping ported from
//! `src/app/api/oauth/codex/bulk-import/route.js` (body
//! normalization, per-item strip/validate/defaults); the JWT
//! backfill (`extractCodexAccountInfo`) and DB write stay JS /
//! caller-supplied. `now_iso` replaces `new Date().toISOString()`.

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

/// Body normalization (`route.js:31-47`): array | `{accounts}` |
/// single object; empty/non-object → `Err("No accounts provided")`.
pub fn normalize_accounts(body: &Value) -> Result<Vec<Value>, String> {
    let accounts: Option<Vec<Value>> = if body.is_array() {
        Some(body.as_array().unwrap().clone())
    } else if body.is_object() {
        match body.get("accounts") {
            Some(Value::Array(items)) => Some(items.clone()),
            _ => Some(vec![body.clone()]),
        }
    } else {
        None
    };
    match accounts {
        Some(v) if !v.is_empty() => Ok(v),
        _ => Err("No accounts provided".to_string()),
    }
}

/// Per-item shaping (`route.js:58-104`): strip server fields,
/// require string `accessToken`, apply defaults. `jwt_info` is the
/// `extractCodexAccountInfo` result the caller computed (or `null`).
/// `expiresAt` needs `now_ms` (JS `Date.now()`), passed in.
pub fn shape_codex_account(
    raw: &Value,
    jwt_info: Option<&Value>,
    now_ms: i64,
    now_iso: &str,
) -> Result<Value, String> {
    if !raw.is_object() {
        return Err("Item is not an object".to_string());
    }
    let mut item = raw.as_object().unwrap().clone();
    for f in ["id", "provider", "authType", "createdAt", "updatedAt"] {
        item.remove(f);
    }
    match item.get("accessToken") {
        Some(Value::String(_)) => {}
        _ => return Err("Missing accessToken".to_string()),
    }
    // providerSpecificData = item.providerSpecificData || {} (:77)
    let mut psd: Map<String, Value> = match item.get("providerSpecificData") {
        Some(v) if js_truthy(Some(v)) => v.as_object().cloned().unwrap_or_default(),
        _ => Map::new(),
    };
    let needs_email = !js_truthy(item.get("email"));
    let needs_account_id = !js_truthy(psd.get("chatgptAccountId"));
    let needs_plan_type = !js_truthy(psd.get("chatgptPlanType"));
    if needs_email || needs_account_id || needs_plan_type {
        if let Some(info) = jwt_info {
            if needs_email && js_truthy(info.get("email")) {
                item.insert("email".into(), info.get("email").unwrap().clone());
            }
            if needs_account_id && js_truthy(info.get("chatgptAccountId")) {
                psd.insert(
                    "chatgptAccountId".into(),
                    info.get("chatgptAccountId").unwrap().clone(),
                );
            }
            if needs_plan_type && js_truthy(info.get("chatgptPlanType")) {
                psd.insert(
                    "chatgptPlanType".into(),
                    info.get("chatgptPlanType").unwrap().clone(),
                );
            }
        }
    }
    if !psd.is_empty() {
        item.insert("providerSpecificData".into(), Value::Object(psd));
    }
    // expiresAt from expiresIn (:97-99); ISO formatting of now_ms stays
    // the caller's (JS Date) — here we only signal via ms offset items:
    // ponytail: the caller formats ISO from now_ms + expiresIn*1000.
    if !js_truthy(item.get("expiresAt")) {
        if let Some(exp) = item.get("expiresIn").and_then(Value::as_f64) {
            if exp > 0.0 && item.get("expiresIn").is_some_and(|v| v.is_number()) {
                item.insert("expiresAtMs".into(), json!(now_ms + (exp * 1000.0) as i64));
            }
        }
    }
    if !item.contains_key("testStatus") {
        item.insert("testStatus".into(), json!("active"));
    }
    if !item.contains_key("isActive") {
        item.insert("isActive".into(), Value::Bool(true));
    }
    if !js_truthy(item.get("lastRefreshAt")) {
        item.insert("lastRefreshAt".into(), Value::String(now_iso.to_string()));
    }
    Ok(Value::Object(item))
}

/// Bulk loop result tally (`route.js:49-51,112-120`) over per-item
/// outcomes the caller produced (DB write stays JS).
pub fn bulk_results(outcomes: &[Result<Value, String>]) -> Value {
    let mut success = 0;
    let mut failed = 0;
    let mut results = Vec::new();
    for (i, outcome) in outcomes.iter().enumerate() {
        match outcome {
            Ok(created) => {
                success += 1;
                results.push(json!({"index": i, "ok": true, "id": created.get("id").cloned().unwrap_or(Value::Null)}));
            }
            Err(e) => {
                failed += 1;
                results.push(json!({"index": i, "ok": false, "error": e}));
            }
        }
    }
    json!({"success": success, "failed": failed, "results": results})
}

/// POST handler — DB IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}
