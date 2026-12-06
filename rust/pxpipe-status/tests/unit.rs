//! Expectations from `route.js:11`.

use pxpipe_status::overlay_settings;
use serde_json::json;

#[test]
fn overlay_rules() {
    let out = overlay_settings(
        &json!({"running": true}),
        &json!({"pxpipeEnabled": true, "pxpipeMinChars": 500, "pxpipeTimeoutMs": 3000}),
    );
    assert_eq!(out["running"], json!(true));
    assert_eq!(out["enabled"], json!(true));
    assert_eq!(out["autoInstall"], json!(false));
    assert_eq!(out["minChars"], json!(500));
    assert_eq!(out["timeoutMs"], json!(3000));
    let empty = overlay_settings(&json!({}), &json!({}));
    assert_eq!(empty["enabled"], json!(false));
    assert_eq!(empty["minChars"], json!(null));
}
