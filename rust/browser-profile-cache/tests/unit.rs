//! Typed smoke tests; expectations pinned to `cases.jsonl` rows.

use browserprofilecache_rs::format_bytes;
use serde_json::json;

#[test]
fn bool_input_is_recorded_error() {
    // Corpus row 1: formatBytes(true) -> error "value.toFixed is not a function".
    let err = format_bytes(&json!(true)).unwrap_err();
    assert!(err.contains("toFixed"), "err={err}");
}
