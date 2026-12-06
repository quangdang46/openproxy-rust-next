//! Expectations from `route.js:65,121`.

use cursor_auto_import::{normalize, normalize_trimmed};
use serde_json::json;

#[test]
fn json_string_unwrap() {
    assert_eq!(normalize(&json!("\"tok\"")), json!("tok"));
    assert_eq!(normalize(&json!("plain")), json!("plain"));
    assert_eq!(normalize(&json!("123")), json!("123"));
    assert_eq!(normalize(&json!(42)), json!(42));
    assert_eq!(normalize(&json!(null)), json!(null));
    assert_eq!(normalize_trimmed("  \"tok\"  "), "tok");
    assert_eq!(normalize_trimmed("  raw  "), "raw");
}
