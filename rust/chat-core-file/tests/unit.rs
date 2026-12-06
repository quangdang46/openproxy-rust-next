//! Typed smoke tests; expectations pinned to `cases.jsonl` rows.

use chat_core_file::{is_token_expiring_soon, strip_continuity_fields};
use serde_json::json;

#[test]
fn strip_continuity_fields_string_passthrough() {
    // Corpus row 1: stripContinuityFields("x") -> "x"
    assert_eq!(strip_continuity_fields(&json!("x")).unwrap(), json!("x"));
}

#[test]
fn is_token_expiring_soon_object_input_false() {
    // Corpus row: isTokenExpiringSoon({a:b}, []) -> false
    assert_eq!(is_token_expiring_soon(&json!({"a": "b"}), &json!([])).unwrap(), json!(false));
}
