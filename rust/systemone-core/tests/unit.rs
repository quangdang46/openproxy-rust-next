//! Typed tests for `systemone-core`; expectations pinned to `cases.jsonl` rows.

use systemone_core::build_systemone_url;
use serde_json::json;
#[test]
fn object_override_errors_trim() {
    // Corpus row 1: buildSystemoneUrl({}, ["a",1]) -> "override?.trim is not a function"
    let err = build_systemone_url(&json!({}), &json!(["a", 1])).unwrap_err();
    assert!(err.contains("trim"), "err={err}");
}
