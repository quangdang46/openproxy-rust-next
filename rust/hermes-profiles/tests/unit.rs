use hermes_profiles::{error_body, has_identity_file, is_valid_profile_name, IDENTITY_FILES};
use serde_json::json;

#[test]
fn name_regex() {
    assert!(is_valid_profile_name("a"));
    assert!(is_valid_profile_name("Abc-1_2"));
    assert!(!is_valid_profile_name(""));
    assert!(!is_valid_profile_name("-x"));
    assert!(!is_valid_profile_name("_x"));
    assert!(!is_valid_profile_name("a b"));
    assert!(!is_valid_profile_name(&"a".repeat(65)));
    assert!(is_valid_profile_name(&"a".repeat(64)));
}

#[test]
fn identity_files() {
    assert_eq!(IDENTITY_FILES, ["config.yaml", ".env", "SOUL.md", "profile.yaml", "auth.json", "state.db"]);
    assert!(has_identity_file(&["x".to_string(), ".env".to_string()]));
    assert!(!has_identity_file(&["x".to_string()]));
    assert_eq!(error_body(), json!({"error": "Failed to list hermes profiles"}));
}
