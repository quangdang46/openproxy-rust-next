//! Expectations from `route.js:31-104,120`.

use api_oauth_codex_bulk_import::{bulk_results, normalize_accounts, shape_codex_account};
use serde_json::json;

#[test]
fn shaping() {
    assert_eq!(normalize_accounts(&json!([{"a": 1}])).unwrap().len(), 1);
    assert_eq!(normalize_accounts(&json!({"accounts": [{"a": 1}]})).unwrap().len(), 1);
    assert_eq!(normalize_accounts(&json!({"a": 1})).unwrap().len(), 1);
    assert_eq!(normalize_accounts(&json!([])).unwrap_err(), "No accounts provided");
    assert_eq!(normalize_accounts(&json!(null)).unwrap_err(), "No accounts provided");

    assert_eq!(shape_codex_account(&json!(5), None, 0, "now").unwrap_err(), "Item is not an object");
    assert_eq!(shape_codex_account(&json!({"x": 1}), None, 0, "now").unwrap_err(), "Missing accessToken");

    let out = shape_codex_account(
        &json!({"id": 1, "provider": "p", "accessToken": "tok", "expiresIn": 60}),
        None,
        1_000,
        "2026-01-01T00:00:00.000Z",
    )
    .unwrap();
    assert!(out.get("id").is_none());
    assert_eq!(out["testStatus"], json!("active"));
    assert_eq!(out["isActive"], json!(true));
    assert_eq!(out["expiresAtMs"], json!(61_000));
    assert_eq!(out["lastRefreshAt"], json!("2026-01-01T00:00:00.000Z"));

    // JWT backfill (:82-91)
    let info = json!({"email": "e@x", "chatgptAccountId": "acc", "chatgptPlanType": "plus"});
    let out = shape_codex_account(&json!({"accessToken": "tok"}), Some(&info), 0, "now").unwrap();
    assert_eq!(out["email"], json!("e@x"));
    assert_eq!(out["providerSpecificData"]["chatgptAccountId"], json!("acc"));
    assert_eq!(out["providerSpecificData"]["chatgptPlanType"], json!("plus"));

    // existing testStatus/isActive preserved (:102-103 undefined-only defaults)
    let out = shape_codex_account(
        &json!({"accessToken": "t", "testStatus": "error", "isActive": false, "lastRefreshAt": "keep"}),
        None, 0, "now",
    )
    .unwrap();
    assert_eq!(out["testStatus"], json!("error"));
    assert_eq!(out["isActive"], json!(false));
    assert_eq!(out["lastRefreshAt"], json!("keep"));

    let out = bulk_results(&[Ok(json!({"id": "c1"})), Err("Missing accessToken".into())]);
    assert_eq!(out, json!({"success": 1, "failed": 1, "results": [
        {"index": 0, "ok": true, "id": "c1"},
        {"index": 1, "ok": false, "error": "Missing accessToken"},
    ]}));
}
