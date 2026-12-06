//! Expectations from `route.js:10,14`.

use codex_profiles::{is_valid_model, is_valid_profile_name};
use serde_json::json;

#[test]
fn profile_name_rules() {
    assert!(is_valid_profile_name(&json!("work-1_a")));
    assert!(!is_valid_profile_name(&json!("config")));
    assert!(!is_valid_profile_name(&json!("CONFIG")));
    assert!(!is_valid_profile_name(&json!("has space")));
    assert!(!is_valid_profile_name(&json!("")));
    assert!(!is_valid_profile_name(&json!(42)));
    assert!(!is_valid_profile_name(&json!(&"a".repeat(65))));
    assert!(is_valid_profile_name(&json!(&"a".repeat(64))));
}

#[test]
fn model_rules() {
    assert!(is_valid_model(&json!("gpt-5")));
    assert!(!is_valid_model(&json!("  ")));
    assert!(!is_valid_model(&json!("bad\nmodel")));
    assert!(!is_valid_model(&json!("bad\"model")));
    assert!(!is_valid_model(&json!(&"m".repeat(257))));
    assert!(is_valid_model(&json!(&"m".repeat(256))));
}
