//! Expectations from `route.js:28,58`.

use api_cli_all_statuses::{from_entries, port};
use serde_json::json;

#[test]
fn tool_ids_and_from_entries() {
    assert_eq!(port::STATUS_TOOL_IDS.len(), 19);
    assert_eq!(port::STATUS_TOOL_IDS[0], "claude");
    assert_eq!(port::STATUS_TOOL_IDS[18], "codewhale");
    let out = from_entries(&[("a".into(), json!(1)), ("b".into(), json!(2)), ("a".into(), json!(3))]);
    assert_eq!(out["a"], json!(3));
    assert_eq!(out["b"], json!(2));
}
