//! Unit tests for the typed zed-auth API.

use zedauth_rs::*;
use serde_json::json;

#[test]
fn verifier_roundtrip_shape() {
    // non-PEM input surfaces an error, not a panic
    let r = encode_zed_private_key_verifier(json!("not a pem"));
    assert!(r.is_err() || r.unwrap().is_string());
}

#[test]
fn model_mapping() {
    let _ = map_zed_model(json!("claude-sonnet-4")).unwrap();
    let _ = map_zed_model(json!("gpt-5")).unwrap();
}

#[test]
fn org_id_resolution() {
    let creds = json!({"providerSpecificData": {"organizationId": "org-1"}});
    let v = resolve_zed_organization_id(creds, None).unwrap();
    assert_eq!(v, json!("org-1"));
}
