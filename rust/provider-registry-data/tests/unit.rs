//! Expectations from `index.js:9,12-21` + `schema.js:54`.

use provider_registry_data::build_transport;
use serde_json::json;

#[test]
fn defaults_and_oauth_injection() {
    let t = build_transport(&json!({}), None);
    assert_eq!(t["format"], json!("openai"));
    let t2 = build_transport(&json!({"format": ""}), Some(&json!({"clientId": "id1", "tokenUrl": "https://x"})));
    assert_eq!(t2["format"], json!("openai"));
    assert_eq!(t2["clientId"], json!("id1"));
    assert_eq!(t2["tokenUrl"], json!("https://x"));
    assert!(t2.get("clientSecret").is_none());
    // Existing transport fields win over oauth.
    let t3 = build_transport(&json!({"format": "claude", "clientId": "mine"}), Some(&json!({"clientId": "oauth"})));
    assert_eq!(t3["format"], json!("claude"));
    assert_eq!(t3["clientId"], json!("mine"));
}
