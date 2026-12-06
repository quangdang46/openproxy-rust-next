//! Expectations from `route.js:7,26-41`.

use api_combos::{combo_duplicate_error, shape_create_combo, valid_combo_name, validate_combo_name};
use serde_json::json;

#[test]
fn name_regex() {
    // route.js:7 /^[a-zA-Z0-9_.\-]+$/
    assert!(valid_combo_name(&json!("a-B_c.d09")));
    assert!(!valid_combo_name(&json!("")));
    assert!(!valid_combo_name(&json!("a b")));
    assert!(!valid_combo_name(&json!("a/b")));
    assert!(!valid_combo_name(&json!("é")));
    // JS RegExp.test coerces via String(): String(42) = "42".
    assert!(valid_combo_name(&json!(42)));
    assert!(!valid_combo_name(&json!(null)));
}

#[test]
fn post_validation_order() {
    // route.js:26 then :31.
    assert_eq!(validate_combo_name(&json!({})).unwrap()["error"], json!("Name is required"));
    assert_eq!(validate_combo_name(&json!({"name": ""})).unwrap()["error"], json!("Name is required"));
    assert_eq!(validate_combo_name(&json!({"name": "a b"})).unwrap()["error"], json!("Name can only contain letters, numbers, -, _ and ."));
    assert_eq!(validate_combo_name(&json!({"name": "ok-1"})), None);
}

#[test]
fn duplicate_verdict() {
    // route.js:38
    assert_eq!(combo_duplicate_error(Some(&json!({"id": "1"}))).unwrap()["error"], json!("Combo name already exists"));
    assert_eq!(combo_duplicate_error(Some(&json!(null))), None);
    assert_eq!(combo_duplicate_error(None), None);
}

#[test]
fn create_shaping_defaults() {
    // route.js:41 `models || []`, `kind || null`
    assert_eq!(
        shape_create_combo(&json!({"name": "c"})),
        json!({"name": "c", "models": [], "kind": null})
    );
    assert_eq!(
        shape_create_combo(&json!({"name": "c", "models": ["m"], "kind": "round-robin"})),
        json!({"name": "c", "models": ["m"], "kind": "round-robin"})
    );
    // Falsy models/kind fall back too (JS `||`).
    assert_eq!(shape_create_combo(&json!({"name": "c", "models": 0, "kind": ""}))["models"], json!([]));
    assert_eq!(shape_create_combo(&json!({"name": "c", "models": 0, "kind": ""}))["kind"], json!(null));
}
