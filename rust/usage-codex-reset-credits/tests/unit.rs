use serde_json::json;
use usage_codex_reset_credits::{connection_guard, consume_response, is_auth_expired_error, is_auth_expired_result, proxy_options, AUTH_EXPIRED_PATTERNS};

#[test]
fn expired_scan() {
    assert_eq!(AUTH_EXPIRED_PATTERNS, ["expired", "authentication", "unauthorized", "401", "re-authorize"]);
    assert!(is_auth_expired_result(&json!({"message": "Token EXPIRED"})));
    assert!(is_auth_expired_result(&json!({"raw": {"detail": "401 from upstream"}})));
    assert!(is_auth_expired_result(&json!({"code": 401})));
    assert!(!is_auth_expired_result(&json!({"message": "boom"})));
    assert!(!is_auth_expired_result(&json!({"message": ""})));
    assert!(is_auth_expired_error(Some("please re-authorize")));
    assert!(!is_auth_expired_error(None));
}

#[test]
fn guard_and_proxy() {
    assert_eq!(connection_guard(&json!(null)).unwrap_err().0, 404);
    assert_eq!(connection_guard(&json!({"provider": "claude", "authType": "oauth"})).unwrap_err().0, 400);
    assert_eq!(connection_guard(&json!({"provider": "codex", "authType": "api_key"})).unwrap_err().1, json!({"error": "Codex reset credits require an OAuth or access-token connection."}));
    assert_eq!(connection_guard(&json!({"provider": "codex", "authType": "oauth"})).unwrap(), (true, false));
    assert_eq!(connection_guard(&json!({"provider": "codex", "authType": "access_token"})).unwrap(), (false, true));
    assert_eq!(proxy_options(&json!({}))["strictProxy"], json!(false));
}

#[test]
fn consume_mapping() {
    let (s, b) = consume_response(&json!({"ok": true, "code": "ok", "windowsReset": 2, "raw": {"credit": {"id": "c1"}}}), "rid-1");
    assert_eq!(s, 200);
    assert_eq!(b, json!({"code": "ok", "reset": true, "windows_reset": 2, "redeemRequestId": "rid-1", "credit": {"id": "c1"}}));
    let (s, b) = consume_response(&json!({"noCredit": true, "windowsReset": 0}), "rid-2");
    assert_eq!(s, 409);
    assert_eq!(b["code"], "no_credit");
    assert_eq!(b["message"], "No Codex reset credits available.");
    let (s, b) = consume_response(&json!({"status": 500}), "rid-3");
    assert_eq!(s, 502);
    assert_eq!(b["code"], "unknown_response");
    let (s, b) = consume_response(&json!({"status": 403, "code": "forbidden", "message": "nope"}), "rid-4");
    assert_eq!(s, 403);
    assert_eq!(b, json!({"code": "forbidden", "reset": false, "windows_reset": null, "message": "nope"}));
}
