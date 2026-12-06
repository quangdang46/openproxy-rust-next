//! Pure core of `src/app/api/usage/stats/route.js`: `period` query-param parsing
//! (`route.js:4,9-13`): default `"7d"`, allow-list validation.
//! The stats/chart fetch (DB IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `VALID_PERIODS` allow-list (`route.js:4`).
pub const VALID_PERIODS: [&str; 6] = ["today", "24h", "7d", "30d", "60d", "all"];

/// Period parsing (`route.js:9-13`): `searchParams.get("period") || "7d"`,
/// then allow-list check. `period_param` is the raw query value
/// (`None`/"" = absent). Returns the period or the error object.
pub fn parse_period(period_param: Option<&str>) -> Result<String, Value> {
    let period = match period_param {
        Some(p) if !p.is_empty() => p,
        _ => "7d",
    };
    if VALID_PERIODS.contains(&period) {
        Ok(period.to_string())
    } else {
        Err(json!({"error": "Invalid period"}))
    }
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}
