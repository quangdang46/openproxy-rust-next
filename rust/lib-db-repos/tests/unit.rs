//! Typed tests for `lib-db-repos`; expectations pinned to `cases.jsonl` rows.

use lib_db_repos::merge_with_defaults;
use serde_json::json;
#[test]
fn merge_with_defaults_object_gets_defaults() {
    // Corpus row 1: mergeWithDefaults({a:{b:c}}) keeps `a` and adds defaults.
    let out = merge_with_defaults(&json!({"a": {"b": "c"}})).unwrap();
    assert_eq!(out["a"], json!({"b": "c"}));
    assert_eq!(out["cloudEnabled"], json!(false));
    assert_eq!(out["tunnelProvider"], json!("cloudflare"));
    assert_eq!(out["stickyRoundRobinLimit"], json!(3));
}
