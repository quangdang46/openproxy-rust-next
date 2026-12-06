//! Typed smoke test aligned to the real port contract.

use kimchi_strip::strip_reasoning_content;
use serde_json::json;

#[test]
fn numeric_body_returns_body_unchanged() {
    // JS original returns undefined for non-object body?.messages miss; typed port
    // returns the (unmutated) body value.
    assert_eq!(strip_reasoning_content(&json!(0)).unwrap(), json!(0));
}
