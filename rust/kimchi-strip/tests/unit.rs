//! Typed smoke test; expectation pinned to `cases.jsonl` row 1.

use kimchi_strip::strip_reasoning_content;
use serde_json::json;

#[test]
fn numeric_body_yields_undefined_marker() {
    // Corpus row 1: stripReasoningContent(0) -> {"$undefined": true}
    assert_eq!(strip_reasoning_content(&json!(0)).unwrap(), json!({"$undefined": true}));
}
