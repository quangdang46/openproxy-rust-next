//! Hand-written tests for the attachment helpers.

use chatgpt_web_attachments::{
    ATTACHMENT_PART_TYPES, extract_attachment_sources, is_attachment_content_part,
};
use serde_json::json;

#[test]
fn content_part_detection() {
    // data:image/... string (case-insensitive prefix)
    assert!(is_attachment_content_part(&json!("data:image/png;base64,AAA")));
    assert!(is_attachment_content_part(&json!("DATA:IMAGE/JPEG;x")));
    assert!(!is_attachment_content_part(&json!("data:text/plain,x")));
    assert!(!is_attachment_content_part(&json!("data:imagex")));
    // typed `type` field, any case
    for t in ATTACHMENT_PART_TYPES {
        assert!(is_attachment_content_part(&json!({"type": t})));
        assert!(is_attachment_content_part(&json!({"type": t.to_uppercase()})));
    }
    assert!(is_attachment_content_part(&json!({"type": "FILE"})));
    // non-matching / non-object values
    assert!(!is_attachment_content_part(&json!({"type": "text"})));
    assert!(!is_attachment_content_part(&json!({"type": 42})));
    assert!(!is_attachment_content_part(&json!("plain string")));
    assert!(!is_attachment_content_part(&json!(null)));
    assert!(!is_attachment_content_part(&json!(true)));
    assert!(!is_attachment_content_part(&json!([])));
    assert!(!is_attachment_content_part(&json!({"a": "b"})));
}

#[test]
fn extract_sources_empty_and_typed() {
    // no messages -> empty
    assert_eq!(extract_attachment_sources(&[]).unwrap(), Vec::<serde_json::Value>::new());
    // messages without content parts -> empty
    let msgs = vec![json!({"role": "user", "content": "hi"})];
    assert_eq!(extract_attachment_sources(&msgs).unwrap(), Vec::<serde_json::Value>::new());
}
