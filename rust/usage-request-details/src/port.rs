//! Pure helper ported from
//! `src/app/api/usage/request-details/route.js`
//! (`redactedDetails`); the GET handler (DB IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Keys replaced with `{"redacted": true}` when present
/// (`route.js:58`).
pub const REDACTED_KEYS: &[&str] = &["request", "providerRequest", "providerResponse", "response"];

/// `redactedDetails(details)`: shallow-copies each detail,
/// replacing the four payload keys (when the key exists, even if
/// null) with `{"redacted": true}`.
pub fn redacted_details(details: &[Value]) -> Value {
    let mut out = Vec::with_capacity(details.len());
    for d in details {
        let mut copy = d.clone();
        if let Some(obj) = copy.as_object_mut() {
            for key in REDACTED_KEYS {
                if obj.contains_key(*key) {
                    obj.insert((*key).to_string(), json!({"redacted": true}));
                }
            }
        }
        out.push(copy);
    }
    Value::Array(out)
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}
