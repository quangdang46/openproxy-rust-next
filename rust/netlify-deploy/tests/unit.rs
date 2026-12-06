//! Expectations from `route.js:13`.

use netlify_deploy::sanitize_site_name;
use serde_json::json;

#[test]
fn site_name_sanitisation() {
    assert_eq!(sanitize_site_name(&json!("My Relay!"), "x1"), "my-relay");
    assert_eq!(sanitize_site_name(&json!("--a--b--"), "x1"), "a-b");
    assert_eq!(sanitize_site_name(&json!("UPPER_case 99"), "x1"), "upper-case-99");
    assert_eq!(sanitize_site_name(&json!(""), "x1"), "relay-x1");
    assert_eq!(sanitize_site_name(&json!("!!!"), "x1"), "relay-x1");
    assert_eq!(sanitize_site_name(&json!(null), "x1"), "relay-x1");
}
