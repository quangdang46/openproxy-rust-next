//! Pure cores ported from `src/app/api/pxpipe/install/route.js`
//! (`{...info, health}` merge + catch body) and
//! `src/lib/pxpipe/install.js` constants; npm install and the
//! post-install health re-check stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `PXPIPE_PACKAGE` (`install.js:7`).
pub const PXPIPE_PACKAGE: &str = "pxpipe-proxy";
/// Install timeout ms (`install.js:9`): 5 minutes.
pub const INSTALL_TIMEOUT_MS: i64 = 300_000;
/// Route `maxDuration` (`route.js:7`), seconds.
pub const MAX_DURATION_SECS: i64 = 300;

/// Success body (`route.js:13`): install info fields with the
/// fresh health result merged last.
pub fn install_body(info: &Value, health: &Value) -> Value {
    let mut out = match info.as_object() { Some(o) => o.clone(), None => serde_json::Map::new() };
    out.insert("health".to_string(), health.clone());
    Value::Object(out)
}

/// Catch body (`route.js:15`): `error.code || null`.
pub fn error_body(message: &str, code: Option<&str>) -> (u16, Value) {
    (500, json!({"error": message, "code": code.map(|c| json!(c)).unwrap_or(Value::Null)}))
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (npm install IO) stays JS".to_string())
}
