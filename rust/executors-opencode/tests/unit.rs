//! Expectations from `opencode.js:23,27,67,95,146`.

use executors_opencode::{descending_time_hex, has_valid_opencode_version, is_opencode_session_id, normalize_session};
use serde_json::json;

#[test]
fn ua_version_gate() {
    assert!(has_valid_opencode_version(&json!("opencode/latest/2.0.0/stable")));
    assert!(has_valid_opencode_version(&json!("OpenCode/Beta/10.3.4/x-1")));
    assert!(!has_valid_opencode_version(&json!("opencode/latest/1.9.9/stable")));
    assert!(!has_valid_opencode_version(&json!("opencode/latest/2.0/stable")));
    assert!(!has_valid_opencode_version(&json!("other/2.0.0/stable")));
    assert!(!has_valid_opencode_version(&json!(null)));
}

#[test]
fn descending_hex_is_bitwise_not_low48() {
    // time=1, counter=1 -> value 0x1001; ~x & mask48 = ...effe.
    assert_eq!(descending_time_hex(1, 1), "ffffffffeffe");
    assert_eq!(descending_time_hex(0, 0), "ffffffffffff");
}

#[test]
fn session_shape_and_normalise() {
    assert!(is_opencode_session_id("ses_0123456789abABCDEFGHIJKLMN"));
    assert!(!is_opencode_session_id("ses_0123456789ABABCDEFGHIJKLMN"));
    assert!(!is_opencode_session_id("ses_short"));
    assert_eq!(normalize_session(&json!("  abc ")), Some("abc".to_string()));
    assert_eq!(normalize_session(&json!("")), None);
    assert_eq!(normalize_session(&json!(42)), None);
}
