use proxy_test::{catch_body, failure_body, probe_input};
use serde_json::json;

#[test]
fn probe_passthrough() {
    assert_eq!(probe_input(&json!({"proxyUrl": "p", "extra": 1})), json!({"proxyUrl": "p", "testUrl": null, "timeoutMs": null}));
}

#[test]
fn failure_shaping() {
    let (s, b) = failure_body(&json!({"status": 502, "error": "bad gw"}));
    assert_eq!(s, 502);
    assert_eq!(b, json!({"ok": false, "error": "bad gw"}));
    let (s2, b2) = failure_body(&json!({}));
    assert_eq!(s2, 500);
    assert_eq!(b2, json!({"ok": false, "error": "Proxy test failed"}));
    // JS `||` on error: "" falls back too.
    assert_eq!(failure_body(&json!({"error": ""})).1, json!({"ok": false, "error": "Proxy test failed"}));
}

#[test]
fn catch_shaping() {
    assert_eq!(catch_body(Some("AbortError"), Some("x")), json!({"ok": false, "error": "Proxy test timed out"}));
    assert_eq!(catch_body(Some("TypeError"), Some("nope")), json!({"ok": false, "error": "nope"}));
    assert_eq!(catch_body(None, None), json!({"ok": false, "error": "Proxy test failed"}));
}
