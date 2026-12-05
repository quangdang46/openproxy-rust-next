//! Typed unit tests for `translate_session_id`.

use executors_opencode_zen::translate_session_id;
use serde_json::{Value, json};

#[test]
fn valid_session_id_passes_through() {
    let id = "ses_debb9066dffevl34eg9JpW7VpB";
    assert_eq!(
        translate_session_id(&json!(id), None).unwrap(),
        id
    );
    // JS trim applies before the regex test.
    assert_eq!(
        translate_session_id(&json!(format!("  {id}  ")), Some("k")).unwrap(),
        id
    );
}

#[test]
fn derived_id_is_deterministic() {
    let a = translate_session_id(&json!("user-123"), Some("my-tool")).unwrap();
    let b = translate_session_id(&json!("user-123"), Some("my-tool")).unwrap();
    assert_eq!(a, b);
    assert!(a.starts_with("ses_"));
    assert_eq!(a.len(), 4 + 12 + 14);
}

#[test]
fn different_tool_or_session_gives_different_id() {
    let base = translate_session_id(&json!("s"), None).unwrap();
    let other_tool = translate_session_id(&json!("s"), Some("other")).unwrap();
    let other_session = translate_session_id(&json!("t"), None).unwrap();
    assert_ne!(base, other_tool);
    assert_ne!(base, other_session);
}

#[test]
fn falsy_session_id_uses_empty_string() {
    // `sessionId || ""` — null/false/0/"" all hash the empty string,
    // so they produce the same id for the same tool.
    let null_id = translate_session_id(&Value::Null, None).unwrap();
    let empty_id = translate_session_id(&json!(""), None).unwrap();
    assert_eq!(null_id, empty_id);
}
