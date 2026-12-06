//! Expectations from `route.js:17-99`.

use api_oauth_cursor_import::{instructions_body, validate_import_input};
use serde_json::json;

#[test]
fn validation_and_instructions() {
    assert_eq!(
        validate_import_input(&json!({})).unwrap_err(),
        json!({"error": "Access token is required", "status": 400})
    );
    assert_eq!(
        validate_import_input(&json!({"accessToken": "t"})).unwrap_err(),
        json!({"error": "Machine ID is required", "status": 400})
    );
    assert_eq!(
        validate_import_input(&json!({"accessToken": 1, "machineId": "m"})).unwrap_err(),
        json!({"error": "Access token is required", "status": 400})
    );
    let (tok, mid) = validate_import_input(&json!({"accessToken": " t ", "machineId": " m "})).unwrap();
    assert_eq!((tok.as_str(), mid.as_str()), ("t", "m"));

    let body = instructions_body(&json!("do it"));
    assert_eq!(body["provider"], json!("cursor"));
    assert_eq!(body["method"], json!("import_token"));
    assert_eq!(body["instructions"], json!("do it"));
    assert_eq!(body["requiredFields"][0]["name"], json!("accessToken"));
    assert_eq!(body["requiredFields"][1]["type"], json!("text"));
}
