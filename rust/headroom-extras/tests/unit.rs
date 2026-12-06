//! Expectations from `route.js:10,25,30,42` + `detect.js:9`.

use headroom_extras::{delete_error_status, is_log_mode, post_error_status, requested_extras};
use serde_json::json;

#[test]
fn cores() {
    assert!(is_log_mode(Some("1")));
    assert!(!is_log_mode(Some("true")));
    assert!(!is_log_mode(None));
    assert_eq!(requested_extras(&json!({"extras": ["code"]})), vec![json!("code")]);
    assert!(requested_extras(&json!({})).is_empty());
    assert!(requested_extras(&json!({"extras": "code"})).is_empty());
    assert_eq!(post_error_status(Some("NO_PYTHON")), 400);
    assert_eq!(post_error_status(Some("OTHER")), 500);
    assert_eq!(delete_error_status(Some("INVALID_EXTRAS")), 400);
    assert_eq!(delete_error_status(None), 500);
    assert_eq!(headroom_extras::port::HEADROOM_COMPRESSION_EXTRAS, &["code", "ml"]);
}
