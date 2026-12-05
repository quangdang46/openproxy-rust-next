//! Typed unit tests for `parse_command_code_error`
//! (`open-sse/executors/commandcode.js`).

use executors_commandcode::parse_command_code_error;
use serde_json::json;

#[test]
fn non_object_event_defaults_to_503() {
    // `true` is truthy but not an object → generic upstream error.
    let out = parse_command_code_error(&json!(true)).unwrap();
    assert_eq!(
        out,
        json!({"statusCode": 503, "message": "CommandCode upstream error", "type": "server_error"})
    );
    // Falsy event → same default.
    let out = parse_command_code_error(&json!(null)).unwrap();
    assert_eq!(out["statusCode"], json!(503));
}

#[test]
fn object_event_without_error_fields() {
    // `{a:"b"}` → event.error/event.message absent → "unknown".
    let out = parse_command_code_error(&json!({"a": "b"})).unwrap();
    assert_eq!(
        out,
        json!({"statusCode": 503, "message": "unknown", "type": "server_error"})
    );
}

#[test]
fn string_error_message_passthrough() {
    let out = parse_command_code_error(&json!({"error": "boom"})).unwrap();
    assert_eq!(out["message"], json!("boom"));
}

#[test]
fn integer_status_code_promoted() {
    let out = parse_command_code_error(&json!({"statusCode": 429, "error": "slow down"})).unwrap();
    assert_eq!(out["statusCode"], json!(429));
    assert_eq!(out["message"], json!("slow down"));
}
