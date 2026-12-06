use api_kiro_social_exchange::{build_connection_payload, success_body, validate_exchange_input};
use serde_json::{json, Value};

#[test]
fn validates_required_fields() {
    assert_eq!(validate_exchange_input(&json!({"code": "c"})), Err(json!({"error": "Missing required fields", "status": 400})));
    assert_eq!(validate_exchange_input(&json!({"code": 0, "codeVerifier": "v", "provider": "google"})), Err(json!({"error": "Missing required fields", "status": 400})));
    assert_eq!(validate_exchange_input(&json!({"code": "", "codeVerifier": "v", "provider": "google"})), Err(json!({"error": "Missing required fields", "status": 400})));
}

#[test]
fn validates_provider() {
    assert_eq!(validate_exchange_input(&json!({"code": "c", "codeVerifier": "v", "provider": "x"})), Err(json!({"error": "Invalid provider", "status": 400})));
    assert_eq!(validate_exchange_input(&json!({"code": "c", "codeVerifier": "v", "provider": "google"})), Ok(json!({"code": "c", "codeVerifier": "v", "provider": "google"})));
}

#[test]
fn payload_shapes() {
    let td = json!({"accessToken": "a", "refreshToken": "r", "profileArn": "arn"});
    let p = build_connection_payload(&td, "github", Some("e@x"), 111);
    assert_eq!(p["providerSpecificData"]["provider"], "Github");
    assert_eq!(p["providerSpecificData"]["authMethod"], "github");
    assert_eq!(p["expiresAtMs"], 111);
    assert_eq!(success_body(&json!({"id": 7, "provider": "kiro", "email": "e@x"})), json!({"success": true, "connection": {"id": 7, "provider": "kiro", "email": "e@x"}}));
    let _: Value = p;
}
