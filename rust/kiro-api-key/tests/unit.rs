//! Expectations from `route.js:15-49,51`.

use kiro_api_key::{build_connection_payload, resolve_region, success_body, validate_api_key_input};
use serde_json::json;

#[test]
fn validation_and_payload() {
    assert_eq!(
        validate_api_key_input(&json!({})).unwrap_err(),
        json!({"error": "API key is required", "status": 400})
    );
    assert_eq!(
        validate_api_key_input(&json!({"apiKey": "  "})).unwrap_err(),
        json!({"error": "API key is required", "status": 400})
    );
    assert_eq!(validate_api_key_input(&json!({"apiKey": " k "})).unwrap(), " k ");
    assert_eq!(resolve_region(&json!({})), "us-east-1");
    assert_eq!(resolve_region(&json!({"region": "eu-west-1"})), "eu-west-1");

    let cred = json!({"accessToken": "at", "region": "us-east-1", "profileArn": "arn"});
    let out = build_connection_payload(&cred, Some(&json!("e@x")), 0);
    assert_eq!(out["authType"], json!("api_key"));
    assert_eq!(out["refreshToken"], json!(null));
    assert_eq!(out["expiresAtMs"], json!(365i64 * 24 * 60 * 60 * 1000));
    assert_eq!(out["providerSpecificData"]["profileArn"], json!("arn"));
    assert_eq!(out["providerSpecificData"]["authMethod"], json!("api_key"));

    let cred2 = json!({"accessToken": "at", "region": "r"});
    let out2 = build_connection_payload(&cred2, None, 0);
    assert!(out2["providerSpecificData"].get("profileArn").is_none());
    assert_eq!(out2["email"], json!(null));

    assert_eq!(
        success_body(&json!({"id": "c1", "provider": "kiro", "email": "e@x"})),
        json!({"success": true, "connection": {"id": "c1", "provider": "kiro", "email": "e@x"}})
    );
}
