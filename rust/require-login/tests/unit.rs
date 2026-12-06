//! Expectations from `route.js:6-13`.

use require_login::{shape_require_login, shape_require_login_fallback};
use serde_json::json;

#[test]
fn defaults_are_true_and_empty() {
    // route.js:7-10 `!== false` defaults, `|| ""` fallbacks.
    assert_eq!(
        shape_require_login(&json!({})),
        json!({"requireLogin": true, "tunnelDashboardAccess": true, "tunnelUrl": "", "tailscaleUrl": ""})
    );
    assert_eq!(shape_require_login(&json!(null))["requireLogin"], json!(true));
}

#[test]
fn explicit_values_respected() {
    let out = shape_require_login(&json!({
        "requireLogin": false, "tunnelDashboardAccess": false,
        "tunnelUrl": "https://t.example", "tailscaleUrl": "https://ts.example"
    }));
    assert_eq!(out["requireLogin"], json!(false));
    assert_eq!(out["tunnelDashboardAccess"], json!(false));
    assert_eq!(out["tunnelUrl"], json!("https://t.example"));
    assert_eq!(out["tailscaleUrl"], json!("https://ts.example"));
    // Only strict `false` flips the defaults (route.js:7 `!== false`).
    assert_eq!(shape_require_login(&json!({"requireLogin": 0}))["requireLogin"], json!(true));
    assert_eq!(shape_require_login(&json!({"requireLogin": null}))["requireLogin"], json!(true));
}

#[test]
fn catch_fallback() {
    // route.js:13
    assert_eq!(shape_require_login_fallback(), json!({"requireLogin": true}));
}
