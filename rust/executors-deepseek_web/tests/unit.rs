//! Typed unit tests for executors-deepseek_web.

use executors_deepseek_web::{extract_user_token, messages_to_prompt};
use serde_json::json;

#[test]
fn extract_user_token_paths() {
    assert_eq!(
        extract_user_token(&json!({"apiKey": "k1", "accessToken": "t1"})),
        Some("k1".to_string())
    );
    assert_eq!(
        extract_user_token(&json!({"accessToken": "t1"})),
        Some("t1".to_string())
    );
    // apiKey falsy → falls through to accessToken.
    assert_eq!(
        extract_user_token(&json!({"apiKey": "", "accessToken": "t1"})),
        Some("t1".to_string())
    );
    // Non-string token → null.
    assert_eq!(extract_user_token(&json!({"apiKey": 42})), None);
    assert_eq!(extract_user_token(&json!({})), None);
    assert_eq!(extract_user_token(&json!(null)), None);
    // JSON-wrapped token.
    assert_eq!(
        extract_user_token(&json!({"apiKey": "{\"value\":\"inner\"}"})),
        Some("inner".to_string())
    );
}

#[test]
fn messages_to_prompt_basic() {
    let msgs = json!([
        {"role": "system", "content": "sys prompt"},
        {"role": "user", "content": "hello"},
        {"role": "assistant", "content": "hi there"},
        {"role": "user", "content": "bye"}
    ]);
    let p = messages_to_prompt(&msgs, None).unwrap();
    assert!(p.contains("sys prompt"));
    assert!(p.contains("User: hello"));
    assert!(p.contains("Assistant: hi there"));
    assert!(p.contains("User: bye"));
}

#[test]
fn messages_to_prompt_errors() {
    // Non-iterable → TypeError.
    let err = messages_to_prompt(&json!(42), None).unwrap_err();
    assert_eq!(err, "messages is not iterable");
    // null message → TypeError reading 'content'.
    let err = messages_to_prompt(&json!([null]), None).unwrap_err();
    assert_eq!(err, "Cannot read properties of null (reading 'content')");
    // Empty array → "".
    assert_eq!(messages_to_prompt(&json!([]), None).unwrap(), "");
}
