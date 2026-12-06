//! Expectations from `route.js:18-21`.

use api_oauth_zed_import::normalize_import_input;
use serde_json::json;

#[test]
fn input_shaping() {
    let out = normalize_import_input(&json!({"accessToken": " tok ", "userId": 42}), "uuid-1");
    assert_eq!(out["accessToken"], json!("tok"));
    assert_eq!(out["userId"], json!("42"));
    assert_eq!(out["systemId"], json!("uuid-1"));
    let out2 = normalize_import_input(&json!({"accessToken": 1, "userId": " u ", "systemId": " sys "}), "uuid-1");
    assert_eq!(out2["accessToken"], json!(""));
    assert_eq!(out2["userId"], json!("u"));
    assert_eq!(out2["systemId"], json!("sys"));
}
