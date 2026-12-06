//! Expectations from `route.js:6-11`.

use usage_request_logs::{logs_error, shape_logs, RECENT_LOGS_LIMIT};
use serde_json::json;

#[test]
fn fixed_limit_and_passthrough() {
    // route.js:6-7
    assert_eq!(RECENT_LOGS_LIMIT, 200);
    assert_eq!(shape_logs(json!([{"a": 1}])), json!([{"a": 1}]));
    assert_eq!(logs_error()["error"], json!("Failed to fetch logs"));
}
