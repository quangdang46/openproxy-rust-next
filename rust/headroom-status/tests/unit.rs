//! Expectations from `route.js:10,13` + `detect.js:49`.

use headroom_status::{overlay_status, resolve_headroom_url};
use serde_json::json;

#[test]
fn url_precedence() {
    assert_eq!(resolve_headroom_url(&json!({"headroomUrl": "http://x:1"}), None), "http://x:1");
    assert_eq!(resolve_headroom_url(&json!({}), Some("http://env:2")), "http://env:2");
    assert_eq!(resolve_headroom_url(&json!({"headroomUrl": ""}), None), "http://localhost:8787");
    assert_eq!(resolve_headroom_url(&json!(null), None), "http://localhost:8787");
}

#[test]
fn overlay() {
    let out = overlay_status(&json!({"installed": true}), "http://localhost:8787", &json!(42));
    assert_eq!(out["url"], json!("http://localhost:8787"));
    assert_eq!(out["managedPid"], json!(42));
    assert_eq!(out["installed"], json!(true));
}
