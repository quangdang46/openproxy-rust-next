//! Expectations from `route.js:21-37`.

use api_keys::{shape_created_key, validate_create_key_name};
use serde_json::json;

#[test]
fn name_required_on_falsy() {
    // route.js:24 `if (!name)`
    for body in [json!({}), json!({"name": null}), json!({"name": ""}), json!({"name": 0}), json!({"name": false})] {
        assert_eq!(validate_create_key_name(&body)["error"], json!("Name is required"));
    }
    assert_eq!(validate_create_key_name(&json!(null))["error"], json!("Name is required"));
}

#[test]
fn truthy_name_passes_through_verbatim() {
    assert_eq!(validate_create_key_name(&json!({"name": "k1"}))["name"], json!("k1"));
    // JS truthiness: non-empty string / non-zero number / [] / {} are truthy.
    assert_eq!(validate_create_key_name(&json!({"name": 7}))["name"], json!(7));
    assert_eq!(validate_create_key_name(&json!({"name": []}))["name"], json!([]));
    assert_eq!(validate_create_key_name(&json!({"name": {}}))["name"], json!({}));
}

#[test]
fn created_key_shaping() {
    // route.js:32-37
    let out = shape_created_key(&json!({"key": "sk", "name": "n", "id": "1", "machineId": "m", "extra": true}));
    assert_eq!(out, json!({"key": "sk", "name": "n", "id": "1", "machineId": "m"}));
    assert_eq!(shape_created_key(&json!({}))["key"], json!(null));
}
