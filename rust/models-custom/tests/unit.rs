//! Expectations from `route.js:8,23` + `models.js:46,58`.

use models_custom::{sanitize_caps, sanitize_transport};
use serde_json::json;

#[test]
fn caps_whitelist() {
    assert_eq!(
        sanitize_caps(&json!({"vision": true, "reasoning": false, "search": true, "junk": 1})),
        json!({"vision": true, "reasoning": false})
    );
    assert_eq!(sanitize_caps(&json!({"search": true})), json!(null));
    assert_eq!(sanitize_caps(&json!(null)), json!(null));
    assert_eq!(sanitize_caps(&json!("x")), json!(null));
}

#[test]
fn transport_whitelist() {
    assert_eq!(sanitize_transport(&json!("gemini-live"), "stt"), json!("gemini-live"));
    assert_eq!(sanitize_transport(&json!("gemini-live"), "llm"), json!(null));
    assert_eq!(sanitize_transport(&json!("other"), "stt"), json!(null));
    assert_eq!(sanitize_transport(&json!(null), "stt"), json!(null));
}
