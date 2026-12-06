//! Expectations from `route.js:21-48`.

use api_models_alias::{shape_set_alias_response, validate_delete_alias, validate_set_alias};
use serde_json::json;

#[test]
fn put_requires_both_fields() {
    // route.js:23 `if (!model || !alias)`
    for body in [json!({}), json!({"model": "m"}), json!({"alias": "a"}), json!({"model": "", "alias": "a"}), json!({"model": "m", "alias": 0})] {
        assert_eq!(validate_set_alias(&body).unwrap()["error"], json!("Model and alias required"));
    }
    assert_eq!(validate_set_alias(&json!({"model": "m", "alias": "a"})), None);
}

#[test]
fn put_response_shape() {
    // route.js:29
    assert_eq!(
        shape_set_alias_response(&json!({"model": "m", "alias": "a"})),
        json!({"success": true, "model": "m", "alias": "a"})
    );
}

#[test]
fn delete_requires_alias_param() {
    // route.js:42 `if (!alias)`; searchParams.get yields string|null.
    assert_eq!(validate_delete_alias(None).unwrap()["error"], json!("Alias required"));
    assert_eq!(validate_delete_alias(Some(&json!(null))).unwrap()["error"], json!("Alias required"));
    assert_eq!(validate_delete_alias(Some(&json!(""))).unwrap()["error"], json!("Alias required"));
    assert_eq!(validate_delete_alias(Some(&json!("x"))), None);
}
