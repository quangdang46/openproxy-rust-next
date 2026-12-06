use api_pxpipe_install::{error_body, install_body, INSTALL_TIMEOUT_MS, MAX_DURATION_SECS, PXPIPE_PACKAGE};
use serde_json::json;

#[test]
fn constants_and_bodies() {
    assert_eq!(PXPIPE_PACKAGE, "pxpipe-proxy");
    assert_eq!(INSTALL_TIMEOUT_MS, 300_000);
    assert_eq!(MAX_DURATION_SECS, 300);
    assert_eq!(install_body(&json!({"installed": true, "version": "1.0"}), &json!({"healthy": true})),
        json!({"installed": true, "version": "1.0", "health": {"healthy": true}}));
    assert_eq!(error_body("npm missing", Some("NPM_NOT_FOUND")), (500, json!({"error": "npm missing", "code": "NPM_NOT_FOUND"})));
}
