//! Expectations from `route.js:9,11`.

use api_pxpipe_logs::{logs_envelope, parse_limit};
use serde_json::json;

#[test]
fn limit_rules() {
    assert_eq!(parse_limit(None), 100.0);
    assert_eq!(parse_limit(Some("abc")), 100.0);
    assert_eq!(parse_limit(Some("0")), 100.0);
    assert_eq!(parse_limit(Some("50")), 50.0);
    assert_eq!(parse_limit(Some("9999")), 500.0);
    assert_eq!(parse_limit(Some("-5")), -5.0);
}

#[test]
fn envelope_reverses() {
    let out = logs_envelope("tail", &[json!(1), json!(2), json!(3)]);
    assert_eq!(out["installLog"], json!("tail"));
    assert_eq!(out["events"], json!([3, 2, 1]));
}
