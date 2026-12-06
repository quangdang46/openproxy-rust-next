//! Expectations from `route.js:12-33`.

use kiro_import_cli_proxy::{build_connection_payload, select_raw_auth, success_body};
use serde_json::json;

#[test]
fn selection_and_payload() {
    assert_eq!(select_raw_auth(&json!({"cliProxyAuth": {"a": 1}, "auth": {"b": 2}})), json!({"a": 1}));
    assert_eq!(select_raw_auth(&json!({"cliProxyAuth": null, "auth": {"b": 2}})), json!({"b": 2}));
    assert_eq!(select_raw_auth(&json!({"json": {"c": 3}})), json!({"c": 3}));
    assert_eq!(select_raw_auth(&json!({"accessToken": "t"})), json!({"accessToken": "t"}));
    // falsy-but-present values win under ?? (:12)
    assert_eq!(select_raw_auth(&json!({"auth": false, "json": {"c": 3}})), json!(false));

    let td = json!({"accessToken": "at", "refreshToken": "rt", "expiresAt": "exp", "providerSpecificData": {"k": 1}});
    let out = build_connection_payload(&td);
    assert_eq!(out["provider"], json!("kiro"));
    assert_eq!(out["email"], json!(null));
    assert_eq!(out["providerSpecificData"], json!({"k": 1}));
    assert_eq!(out["testStatus"], json!("active"));
    assert_eq!(
        success_body(&json!({"id": "c1", "provider": "kiro", "email": "e"})),
        json!({"success": true, "connection": {"id": "c1", "provider": "kiro", "email": "e"}})
    );
}
