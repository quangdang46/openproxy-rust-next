//! Pure cores ported from
//! `src/app/api/translator/send/route.js`
//! (`persistRefreshedCredentials` update shaping, POST pre-checks,
//! active-connection pick, credentials projection); executor/DB
//! IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `persistRefreshedCredentials` updateData shaping
/// (`route.js:7-34`): truthy token fields copy over; `expiresIn`
/// (truthy) derives `expiresAt` from `now_ms` (JS `Date.now()`),
/// else an explicit `expiresAt` passes through; providerSpecific
/// updates merge copilot fields and layer over the connection's.
pub fn refreshed_update_data(connection: &Value, new_credentials: &Value, now_ms: i64) -> Value {
    let mut update = Map::new();
    for field in ["accessToken", "refreshToken", "idToken", "lastRefreshAt"] {
        if let Some(v) = new_credentials.get(field) {
            if truthy(v) {
                update.insert(field.to_string(), v.clone());
            }
        }
    }
    if let Some(exp) = new_credentials.get("expiresIn").filter(|v| truthy(v)) {
        update.insert("expiresIn".to_string(), exp.clone());
        let seconds = exp.as_f64().unwrap_or(0.0);
        let at_ms = now_ms as f64 + seconds * 1000.0;
        update.insert("expiresAt".to_string(), Value::String(iso_from_epoch_ms(at_ms)));
    } else if let Some(at) = new_credentials.get("expiresAt").filter(|v| truthy(v)) {
        update.insert("expiresAt".to_string(), at.clone());
    }

    let mut psd_updates = new_credentials
        .get("providerSpecificData")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for field in ["copilotToken", "copilotTokenExpiresAt"] {
        if let Some(v) = new_credentials.get(field).filter(|v| truthy(v)) {
            psd_updates.insert(field.to_string(), v.clone());
        }
    }
    if !psd_updates.is_empty() {
        let mut merged = connection
            .get("providerSpecificData")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        merged.extend(psd_updates);
        update.insert("providerSpecificData".to_string(), Value::Object(merged));
    }
    Value::Object(update)
}

/// ISO-8601 UTC from epoch ms (JS `Date#toISOString`, `.sssZ`).
fn iso_from_epoch_ms(ms: f64) -> String {
    let total_ms = ms.round() as i64;
    let (sec, msec) = (total_ms.div_euclid(1000), total_ms.rem_euclid(1000));
    let days = sec.div_euclid(86400);
    let sod = sec.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{msec:03}Z",
        sod / 3600,
        (sod % 3600) / 60,
        sod % 60
    )
}

/// Howard Hinnant's civil-from-days algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// POST pre-check (`route.js:38`).
pub fn send_precheck(body: &Value) -> Option<Value> {
    let ok = ["provider", "model", "body"]
        .iter()
        .all(|k| body.get(k).is_some_and(truthy));
    if ok {
        None
    } else {
        Some(json!({"success": false, "error": "provider, model, and body required"}))
    }
}

/// `connections.find(c => c.isActive !== false)` (`route.js:44`).
pub fn first_active_connection(connections: &[Value]) -> Option<Value> {
    connections
        .iter()
        .find(|c| c.get("isActive") != Some(&Value::Bool(false)))
        .cloned()
}

/// POST credentials projection (`route.js:49`): copilot fields are
/// lifted out of `providerSpecificData`.
pub fn project_credentials(connection: &Value) -> Value {
    let get = |k: &str| connection.get(k).cloned().unwrap_or(Value::Null);
    let psd = connection.get("providerSpecificData").cloned().unwrap_or(Value::Null);
    json!({
        "apiKey": get("apiKey"),
        "accessToken": get("accessToken"),
        "refreshToken": get("refreshToken"),
        "idToken": get("idToken"),
        "lastRefreshAt": get("lastRefreshAt"),
        "connectionId": get("id"),
        "copilotToken": psd.get("copilotToken").cloned().unwrap_or(Value::Null),
        "copilotTokenExpiresAt": psd.get("copilotTokenExpiresAt").cloned().unwrap_or(Value::Null),
        "projectId": get("projectId"),
        "providerSpecificData": psd,
    })
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (executor IO) stays JS".to_string())
}
