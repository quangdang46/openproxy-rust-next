use serde_json::json;
use usage_claude_reset::{connection_guard, consume_response, proxy_options};

#[test]
fn guard() {
    assert_eq!(connection_guard(&json!(null)).unwrap_err().0, 404);
    let (s, b) = connection_guard(&json!({"provider": "codex", "authType": "oauth"})).unwrap_err();
    assert_eq!(s, 400);
    assert_eq!(b, json!({"error": "Limit reset is only available for Claude OAuth connections."}));
    assert_eq!(connection_guard(&json!({"provider": "claude", "authType": "oauth"})).unwrap(), "claude");
}

#[test]
fn proxy_shaping() {
    let p = proxy_options(&json!({"connectionProxyEnabled": true, "connectionProxyUrl": "http://p:1", "connectionNoProxy": "localhost"}));
    assert_eq!(p, json!({"connectionProxyEnabled": true, "connectionProxyUrl": "http://p:1", "connectionNoProxy": "localhost", "vercelRelayUrl": "", "strictProxy": false}));
    // strict === true: truthy non-bool does not enable
    assert_eq!(proxy_options(&json!({"connectionProxyEnabled": 1}))["connectionProxyEnabled"], json!(false));
}

#[test]
fn consume_mapping() {
    let (s, b) = consume_response(&json!({"ok": true, "x": 1}));
    assert_eq!(s, 200);
    assert_eq!(b, json!({"ok": true, "x": 1}));
    let (s, b) = consume_response(&json!({"ok": false, "status": 429, "reason": "no_grant"}));
    assert_eq!(s, 429);
    assert_eq!(b["message"], "Reset not applied: no_grant");
    let (s, b) = consume_response(&json!({"ok": false, "status": 500}));
    assert_eq!(s, 409);
    assert_eq!(b["message"], "Reset not applied: unknown");
    let (_, b) = consume_response(&json!({"message": "denied"}));
    assert_eq!(b["message"], "denied");
}
