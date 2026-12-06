//! Expectations from `route.js:6,32-54,74`.

use _id_::{combo_duplicate_error, delete_reset_name, rotation_reset_names, valid_combo_name, validate_update_name};
use serde_json::json;

#[test]
fn name_regex() {
    assert!(valid_combo_name(&json!("a-B_c.d09")));
    assert!(!valid_combo_name(&json!("a b")));
    assert!(valid_combo_name(&json!(42)));
}

#[test]
fn update_name_checked_only_when_truthy() {
    // route.js:32 `if (body.name)`
    assert_eq!(validate_update_name(&json!({})), None);
    assert_eq!(validate_update_name(&json!({"name": ""})), None);
    assert_eq!(validate_update_name(&json!({"name": "a b"})).unwrap()["error"], json!("Name can only contain letters, numbers, -, _ and ."));
    assert_eq!(validate_update_name(&json!({"name": "ok"})), None);
}

#[test]
fn duplicate_excludes_self() {
    // route.js:39 `existing && existing.id !== id`
    let existing = json!({"id": "7", "name": "c"});
    assert_eq!(combo_duplicate_error(Some(&existing), &json!("8")).unwrap()["error"], json!("Combo name already exists"));
    assert_eq!(combo_duplicate_error(Some(&existing), &json!("7")), None);
    assert_eq!(combo_duplicate_error(Some(&json!(null)), &json!("7")), None);
    assert_eq!(combo_duplicate_error(None, &json!("7")), None);
}

#[test]
fn rotation_reset_selection() {
    // route.js:53-54
    let prev = json!({"name": "old"});
    assert_eq!(rotation_reset_names(Some(&prev), &json!({"name": "new"})), vec![json!("old"), json!("new")]);
    assert_eq!(rotation_reset_names(Some(&prev), &json!({"name": "old"})), vec![json!("old")]);
    assert_eq!(rotation_reset_names(Some(&json!({"name": ""})), &json!({"name": "new"})), vec![json!("new")]);
    assert_eq!(rotation_reset_names(None, &json!({})), Vec::<serde_json::Value>::new());
    // route.js:74
    assert_eq!(delete_reset_name(Some(&prev)), Some(json!("old")));
    assert_eq!(delete_reset_name(Some(&json!({"name": ""}))), None);
    assert_eq!(delete_reset_name(None), None);
}
