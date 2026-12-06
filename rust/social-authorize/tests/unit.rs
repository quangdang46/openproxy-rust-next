use social_authorize::validate_provider;
use serde_json::json;

#[test]
fn provider_guard() {
    assert_eq!(validate_provider(Some("google")).unwrap(), "google");
    assert_eq!(validate_provider(Some("github")).unwrap(), "github");
    for bad in [None, Some(""), Some("Google"), Some("x")] {
        assert_eq!(validate_provider(bad), Err(json!({"error": "Invalid provider. Use 'google' or 'github'", "status": 400})));
    }
}
