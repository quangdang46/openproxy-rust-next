//! Typed tests for `qoder-attachments`; expectations pinned to `cases.jsonl` rows.

use qoder_attachments::{build_multipart_file, clear_qoder_upload_cache};
use serde_json::json;
#[test]
fn build_multipart_file_object_buffer_errors() {
    // Corpus row 1: object buffer -> Buffer/Uint8Array type error.
    let err = build_multipart_file(&json!({"a": {"b": "c"}}), &json!({"a": {"b": "c"}})).unwrap_err();
    assert!(err.contains("Buffer"), "err={err}");
}
#[test]
fn clear_cache_returns_undefined_marker() {
    // Corpus row: clearQoderUploadCache() -> {"$undefined": true}
    assert_eq!(clear_qoder_upload_cache().unwrap(), json!({"$undefined": true}));
}

