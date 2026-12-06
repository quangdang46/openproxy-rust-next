//! Expectations from `route.js:56-64`.

use serde_json::json;
use usage_request_details::redacted_details;

#[test]
fn payload_keys_redacted_others_kept() {
    let details = vec![json!({
        "model": "gpt-5",
        "request": {"messages": []},
        "providerResponse": null,
        "status": 200
    })];
    let out = redacted_details(&details);
    assert_eq!(out[0]["request"], json!({"redacted": true}));
    assert_eq!(out[0]["providerResponse"], json!({"redacted": true}));
    assert_eq!(out[0]["model"], json!("gpt-5"));
    assert!(out[0].get("response").is_none());
    assert_eq!(redacted_details(&[]), json!([]));
}
