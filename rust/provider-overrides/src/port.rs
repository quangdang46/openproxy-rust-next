//! Pure validation ported from
//! `src/app/api/providers/[id]/overrides/route.js`
//! (`normalizeOverride`); the settings DB read/write and
//! `resolveProviderAlias` lookup stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `MAX_HEADERS` (`route.js:9`).
pub const MAX_HEADERS: usize = 20;
/// `MAX_HEADER_VALUE_LENGTH` (`route.js:10`).
pub const MAX_HEADER_VALUE_LENGTH: usize = 8192;
/// `BLOCKED_HEADERS` (`route.js:14-22`), lowercased.
pub const BLOCKED_HEADERS: &[&str] = &[
    "host", "content-length", "content-type", "connection", "transfer-encoding", "authorization",
    "cookie",
];

/// `normalizeOverride({headers})` (`route.js:28-59`). Returns
/// `{override}` (null when no headers survive — delete) or `{error}`.
/// Note the order: count check (over filtered entries) precedes the
/// per-entry checks in object order (`:35-53`).
pub fn normalize_override(body: &Value) -> Value {
    let out = Map::new();
    let headers = body.get("headers");
    let present = match headers {
        None | Some(Value::Null) => false,
        _ => true,
    };
    if present {
        let headers = headers.unwrap();
        if !headers.is_object() {
            return json!({"error": "headers must be an object"});
        }
        let obj = headers.as_object().unwrap();
        // entries filtered by `v !== "" && v != null` (:35)
        let entries: Vec<(&String, &Value)> = obj
            .iter()
            .filter(|(_, v)| !matches!(v, Value::Null) && !(v.as_str() == Some("")))
            .collect();
        if entries.len() > MAX_HEADERS {
            return json!({"error": format!("Too many headers (max {MAX_HEADERS})")});
        }
        let mut clean = Map::new();
        for (name, value) in entries {
            // HEADER_NAME_RE /^[A-Za-z0-9-]+$/ (:12,41)
            if name.is_empty()
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return json!({"error": format!("Invalid header name: {name}")});
            }
            let Some(value_str) = value.as_str() else {
                return json!({"error": format!("Invalid value for header {name}")});
            };
            if value_str.contains('\r') || value_str.contains('\n') {
                return json!({"error": format!("Invalid value for header {name}")});
            }
            // JS `.length` is UTF-16 code units (:47).
            if value_str.encode_utf16().count() > MAX_HEADER_VALUE_LENGTH {
                return json!({"error": format!("Header {name} value too long (max {MAX_HEADER_VALUE_LENGTH})")});
            }
            if BLOCKED_HEADERS.contains(&name.to_lowercase().as_str()) {
                return json!({"error": format!("Header {name} cannot be overridden")});
            }
            clean.insert(name.clone(), Value::String(value_str.to_string()));
        }
        let mut out = out;
        if !clean.is_empty() {
            out.insert("headers".to_string(), Value::Object(clean));
        }
        if out.is_empty() {
            return json!({"override": Value::Null});
        }
        return json!({"override": Value::Object(out)});
    }
    json!({"override": Value::Null})
}

/// GET handler — DB IO; stays JS.
pub async fn get(request: Value, arg1: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &arg1, &stdout);
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// PUT handler — DB IO; stays JS.
pub async fn put(request: Value, arg1: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &arg1, &stdout);
    Err("js_only: PUT route handler (DB IO) stays JS".to_string())
}
