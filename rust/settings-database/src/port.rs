//! Pure helper ported from
//! `src/app/api/settings/database/route.js` (`isCliRequest`);
//! GET/POST handlers (DB IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `CLI_TOKEN_HEADER = "x-9r-cli-token"` (`route.js:7`).
pub const CLI_TOKEN_HEADER: &str = "x-9r-cli-token";

/// `isCliRequest(request)` (`route.js:10`): `Boolean(headers.get(...))`
/// — any non-empty header value counts. `headers` is a
/// `[(name, value)]` array; lookup is case-insensitive.
pub fn is_cli_request(headers: &Value) -> bool {
    headers.as_array().is_some_and(|arr| {
        arr.iter().any(|e| {
            let pair = e.as_array();
            let (name, value) = match pair {
                Some(a) => (
                    a.first().and_then(Value::as_str),
                    a.get(1).and_then(Value::as_str),
                ),
                None => (
                    e.get("name").and_then(Value::as_str),
                    e.get("value").and_then(Value::as_str),
                ),
            };
            name.is_some_and(|n| n.eq_ignore_ascii_case(CLI_TOKEN_HEADER))
                && value.is_some_and(|v| !v.is_empty())
        })
    })
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}
