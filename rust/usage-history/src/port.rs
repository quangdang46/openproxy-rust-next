//! `src/app/api/usage/history/route.js` has NO pure logic: GET
//! takes no params and returns `getUsageStats()` verbatim
//! (`route.js:4-7`). DB IO stays JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// GET handler — IO; stays JS. No pure query-param or shaping logic.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}
