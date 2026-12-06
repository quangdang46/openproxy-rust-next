//! Pure core of `src/app/api/usage/request-logs/route.js`: the fixed recent-logs limit
//! (`route.js:6` `getRecentLogs(200)`). The logs pass through
//! verbatim; the DB fetch stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Fixed limit passed to `getRecentLogs` (`route.js:6`).
pub const RECENT_LOGS_LIMIT: u32 = 200;

/// Response shaping (`route.js:7`): the fetched logs array is
/// returned as-is.
pub fn shape_logs(logs: Value) -> Value {
    logs
}

/// Error body on fetch failure (`route.js:11`).
pub fn logs_error() -> Value {
    json!({"error": "Failed to fetch logs"})
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}
