//! Expectations from `route.js:6-9` (no input validation exists).

use reset_password::{reset_password_success, reset_password_update};
use serde_json::json;

#[test]
fn update_payload_clears_password() {
    // route.js:8
    assert_eq!(reset_password_update(), json!({"password": null}));
}

#[test]
fn success_response() {
    // route.js:9
    assert_eq!(reset_password_success(), json!({"success": true}));
}
