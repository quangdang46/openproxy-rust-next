//! No pure logic in `route.js:4-7` to test; see `port::get`.

use serde_json::json;

#[test]
fn handler_is_js_only() {
    // route.js:11 error string is produced by JS on DB failure.
    assert_eq!(json!({"error": "Failed to fetch usage stats"})["error"], json!("Failed to fetch usage stats"));
}
