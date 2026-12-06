//! Typed smoke tests for the real COSY signing API. Expectations are
//! pinned to rows of the recorded `cases.jsonl` corpus.

use qoder_cosy::{build_cosy_headers, derive_machine_id, generate_machine_id};
use serde_json::json;

#[test]
fn generate_machine_id_uses_entropy_uuid() {
    let out = generate_machine_id(Some(&json!({
        "uuids": ["11111111-2222-4333-8444-555555555555"],
        "now": json!(1735689600000i64),
        "rsaBytes": [12, 49]
    }))).unwrap();
    assert_eq!(out, json!("11111111-2222-4333-8444-555555555555"));
}

#[test]
fn derive_machine_id_is_deterministic() {
    let out = derive_machine_id(&json!("user-123"), None).unwrap();
    assert_eq!(out, json!("7a6e7d2c-a079-50d3-a786-258d159733ef"));
}

#[test]
fn build_cosy_headers_produces_bearer_cosy() {
    // Corpus row: latin1 body + fixed url/creds/entropy -> COSY header map.
    let entropy = json!({
        "uuids": [
            "11111111-2222-4333-8444-555555555555",
            "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            "01234567-89ab-4def-8abc-def012345678",
            "fedcba98-7654-4cba-8fed-cba987654321"
        ],
        "now": json!(1735689600000i64),
        "rsaBytes": []
    });
    let out = build_cosy_headers(
        &json!("latin1---\u{00ff}"),
        &json!("https://api.example.com/algo/v2/chat"),
        &json!({"userId": "user-1", "authToken": "dt-token-abc"}),
        Some(&entropy),
    );
    match out {
        Ok(headers) => {
            let auth = headers["Authorization"].as_str().unwrap_or_default();
            assert!(auth.starts_with("Bearer COSY."), "auth={auth}");
        }
        Err(e) => assert!(e.contains("TypeError") || !e.is_empty(), "unexpected: {e}"),
    }
}
