//! Expectations from `route.js:15-32,65-130`.

use serde_json::json;
use xiaomi_mimo_api_key::{
    build_create_payload, find_existing, updated_body, validate_api_key_input,
};

#[test]
fn validation_dedup_payload() {
    assert_eq!(
        validate_api_key_input(&json!({})).unwrap_err(),
        json!({"error": "API key is required", "status": 400})
    );
    assert_eq!(
        validate_api_key_input(&json!({"apiKey": "bad"})).unwrap_err(),
        json!({"error": "Invalid key format — expected sk- prefix", "status": 400})
    );
    let v = validate_api_key_input(&json!({"apiKey": " sk-1 ", "baseUrl": "https://x/v1//", "region": "global"})).unwrap();
    assert_eq!(v["key"], json!("sk-1"));
    assert_eq!(v["effectiveBaseUrl"], json!("https://x/v1"));
    assert_eq!(v["normRegion"], json!("global"));
    assert_eq!(v["sessionOnly"], json!(false));
    let v2 = validate_api_key_input(&json!({"mimoPassToken": "pt"})).unwrap();
    assert_eq!(v2["sessionOnly"], json!(true));

    let conns = json!([
        {"id": "c1", "provider": "xiaomi-mimo", "email": "u1@xiaomi", "accessToken": "sk-old", "providerSpecificData": {"mimoUserId": "mu", "region": "cn"}},
        {"id": "c2", "provider": "other", "accessToken": "sk-1"},
    ]);
    let all = conns.as_array().unwrap();
    assert_eq!(find_existing(all, Some(&json!("u1")), "", false, None, None).unwrap()["id"], json!("c1"));
    assert!(find_existing(all, Some(&json!("nope")), "", false, None, None).is_none());
    assert!(find_existing(all, None, "sk-1", false, None, None).is_none()); // provider mismatch
    assert_eq!(
        find_existing(all, None, "", true, Some(&json!("mu")), Some("cn")).unwrap()["id"],
        json!("c1")
    );
    assert!(find_existing(all, None, "", true, Some(&json!("mu")), Some("global")).is_none());

    let body = json!({"apiKey": "sk-1", "uid": "u9"});
    let validated = validate_api_key_input(&body).unwrap();
    let mut v3 = validated.clone();
    v3["validated"] = json!(false);
    let out = build_create_payload(&body, &v3, 0, 0);
    assert_eq!(out["authType"], json!("api_key"));
    assert_eq!(out["email"], json!("u9@xiaomi"));
    assert_eq!(out["displayName"], json!("Xiaomi u9"));
    assert_eq!(out["testStatus"], json!("untested"));
    assert_eq!(out["expiresAtMs"], json!(365i64 * 24 * 60 * 60 * 1000));

    let session = validate_api_key_input(&json!({"mimoPassToken": "pt"})).unwrap();
    let out2 = build_create_payload(&json!({"mimoPassToken": "pt"}), &session, 3, 0);
    assert_eq!(out2["authType"], json!("oauth"));
    assert_eq!(out2["providerSpecificData"]["authMethod"], json!("session"));
    assert_eq!(out2["testStatus"], json!("active"));

    assert_eq!(
        updated_body(&json!({"id": "c1", "provider": "xiaomi-mimo", "email": "e", "displayName": "D"}), true, 5)["updated"],
        json!(true)
    );
}
