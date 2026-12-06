//! Pure cores ported from
//! `src/app/api/oauth/xiaomi-mimo/login/status/route.js`
//! (session verdict + response bodies); session identity
//! extraction is already ported in `rust/src-lib`
//! (`read_session_identity`) and stays a parameter here, cookie
//! attach/clear stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `SESSION_COOKIE` (`mimoLoginSession.js:22`).
pub const SESSION_COOKIE: &str = "9r_mimo_login";

/// Session verdict (`route.js:14-23`): expired when no session or
/// a supplied `state` mismatches `sess.state`; otherwise the
/// effective status (`done` once an identity exists).
/// Returns `(status, body)` mirroring the route responses.
pub fn poll_verdict(query_state: Option<&str>, sess: Option<&Value>, identity: Option<&Value>) -> (u16, Value) {
    let state = query_state.unwrap_or("");
    match sess {
        None => (404, json!({"status": "expired"})),
        Some(s) => {
            let sess_state = s.get("state").and_then(Value::as_str).unwrap_or("");
            if !state.is_empty() && sess_state != state {
                return (404, json!({"status": "expired"}));
            }
            let status = s.get("status").and_then(Value::as_str).unwrap_or_default();
            let effective = if status == "done" || truthy_identity(identity) { "done" } else { "pending" };
            let region = s.get("region").cloned().unwrap_or(Value::Null);
            if effective == "done" {
                match identity {
                    Some(id) if id.is_object() => {
                        let mut body = serde_json::Map::new();
                        body.insert("status".into(), json!("done"));
                        body.insert("region".into(), region);
                        for (k, v) in id.as_object().unwrap() { body.insert(k.clone(), v.clone()); }
                        (200, Value::Object(body))
                    }
                    _ => (200, json!({"status": "error", "error": "session captured but passToken missing"})),
                }
            } else {
                (200, json!({"status": "pending", "region": region}))
            }
        }
    }
}

fn truthy_identity(id: Option<&Value>) -> bool {
    matches!(id, Some(v) if v.is_object())
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (session cookie IO) stays JS".to_string())
}
