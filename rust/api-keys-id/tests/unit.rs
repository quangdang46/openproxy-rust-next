//! Expectations from `route.js:25-38,55-57`.

use api_keys_id::{key_not_found_error, shape_key_update};
use serde_json::json;

#[test]
fn update_shaping_present_fields_only() {
    // route.js:33-34 `!== undefined` on each field independently.
    assert_eq!(shape_key_update(&json!({}), None), json!({}));
    assert_eq!(shape_key_update(&json!({"isActive": false}), None), json!({"isActive": false}));
    assert_eq!(shape_key_update(&json!({"isActive": true, "name": "x"}), None), json!({"isActive": true}));
    // null stands in for `undefined` in JSON: field skipped.
    assert_eq!(shape_key_update(&json!({"isActive": null}), None), json!({}));
    // isActive copied verbatim, no coercion (route.js:33).
    assert_eq!(shape_key_update(&json!({"isActive": 0}), None), json!({"isActive": 0}));
}

#[test]
fn access_uses_prevalidated_value() {
    // route.js:37 `updateData.access = checked.value`.
    let body = json!({"access": {"restricted": true, "allow": ["a"]}});
    let checked = json!({"restricted": true, "allow": ["a"]});
    assert_eq!(shape_key_update(&body, Some(&checked)), json!({"access": checked}));
    // Without a checked value the field is left to the JS validator.
    assert_eq!(shape_key_update(&body, None), json!({}));
}

#[test]
fn not_found_verdict() {
    // route.js:28,55 `if (!key)`
    assert_eq!(key_not_found_error(None).unwrap()["error"], json!("Key not found"));
    assert_eq!(key_not_found_error(Some(&json!(null))).unwrap()["error"], json!("Key not found"));
    assert_eq!(key_not_found_error(Some(&json!(""))).unwrap()["error"], json!("Key not found"));
    assert_eq!(key_not_found_error(Some(&json!({"id": "1"}))), None);
    assert_eq!(key_not_found_error(Some(&json!({"id": "1"}))), None);
}
