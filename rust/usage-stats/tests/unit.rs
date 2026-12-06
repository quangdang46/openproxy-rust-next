//! Expectations from `route.js:4,9-13`.

use usage_stats::parse_period;
use serde_json::json;

#[test]
fn default_period() {
    // route.js:9 `searchParams.get("period") || "7d"`
    assert_eq!(parse_period(None).unwrap(), "7d");
    assert_eq!(parse_period(Some("")).unwrap(), "7d");
}

#[test]
fn valid_periods_pass() {
    // route.js:4
    for p in ["today", "24h", "7d", "30d", "60d", "all"] {
        assert_eq!(parse_period(Some(p)).unwrap(), p);
    }
}

#[test]
fn invalid_period_rejected() {
    // route.js:11-12
    assert_eq!(parse_period(Some("1h")).unwrap_err()["error"], json!("Invalid period"));
    assert_eq!(parse_period(Some("7D")).unwrap_err()["error"], json!("Invalid period"));
    assert_eq!(parse_period(Some(" today")).unwrap_err()["error"], json!("Invalid period"));
}
