//! Expectations from `src/app/api/models/catalog-sync/route.js`.

use catalog_sync::{catalog_summary, get_body, post_busy_body, post_success_body};
use serde_json::json;

#[test]
fn catalog_summary_counts() {
    // route.js:12-17
    let parsed = json!({"syncedAt": "2026-01-01T00:00:00Z", "models": {"a": {}, "b": {}}, "providers": {"p": {}}});
    let summary = catalog_summary(&parsed, 4096);
    assert_eq!(summary["syncedAt"], json!("2026-01-01T00:00:00Z"));
    assert_eq!(summary["models"], json!(2));
    assert_eq!(summary["providers"], json!(1));
    assert_eq!(summary["bytes"], json!(4096));
    // Missing sections count as 0 (route.js:14-15 `parsed.models || {}`).
    let empty = catalog_summary(&json!({}), 0);
    assert_eq!(empty["models"], json!(0));
    assert_eq!(empty["providers"], json!(0));
    assert_eq!(empty["syncedAt"], serde_json::Value::Null);
}

#[test]
fn response_shapes() {
    // route.js:21, 28, 30
    assert_eq!(get_body(&json!({"lastSyncAt": 1}), None), json!({"lastSyncAt": 1, "catalog": null}));
    assert_eq!(post_busy_body(""), json!({"error": "sync in progress"}));
    assert_eq!(post_busy_body("disk full"), json!({"error": "disk full"}));
    assert_eq!(post_success_body(&json!({"synced": 3})), json!({"success": true, "result": {"synced": 3}}));
}
