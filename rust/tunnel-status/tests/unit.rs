use tunnel_status::{cache_stale, status_body, STATUS_CACHE_TTL_MS};
use serde_json::json;

#[test]
fn ttl_verdict() {
    assert_eq!(STATUS_CACHE_TTL_MS, 3000);
    assert!(cache_stale(None, 1000));
    assert!(!cache_stale(Some(1000), 3999));
    assert!(cache_stale(Some(1000), 4000));
}

#[test]
fn body_overlay() {
    assert_eq!(status_body(&json!({"running": true}), &json!({"installed": false})), json!({"running": true, "download": {"installed": false}}));
    assert_eq!(status_body(&json!(null), &json!(1)), json!({"download": 1}));
}
