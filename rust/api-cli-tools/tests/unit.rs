//! Expectations from `resolveApiKey.js:25-29`.

use api_cli_tools::caller_key;

#[test]
fn caller_key_rules() {
    assert_eq!(caller_key(Some(" sk-real ")), Some("sk-real".to_string()));
    assert_eq!(caller_key(Some("sk_9router")), None);
    assert_eq!(caller_key(Some(" sk_9router ")), None);
    assert_eq!(caller_key(Some("  ")), None);
    assert_eq!(caller_key(None), None);
}
