//! Typed tests for `oauth-credential-manager`; expectations pinned to `cases.jsonl` rows.

use oauth_credential_manager::{get_credential_expiry_ms, get_credential_last_refresh_ms, is_codex_refresh_stale, merge_provider_specific_data, should_refresh_credentials};
use serde_json::json;
#[test]
fn null_credentials_yield_null_expiry() {
    // Corpus rows: getCredentialExpiryMs(null) -> null; getCredentialLastRefreshMs(true) -> null
    assert_eq!(get_credential_expiry_ms(&json!(null)).unwrap(), serde_json::Value::Null);
    assert_eq!(get_credential_last_refresh_ms(&json!(true)).unwrap(), serde_json::Value::Null);
}
#[test]
fn bogus_object_is_stale_and_not_refreshable() {
    // Corpus rows: isCodexRefreshStale({a:{b:c}}, "x", true) -> true; shouldRefreshCredentials(true, {a:{b:c}}, "x") -> false
    assert_eq!(is_codex_refresh_stale(&json!({"a": {"b": "c"}}), Some(&json!("x")), Some(&json!(true))).unwrap(), json!(true));
    assert_eq!(should_refresh_credentials(&json!(true), &json!({"a": {"b": "c"}}), Some(&json!("x"))).unwrap(), json!(false));
}
#[test]
fn merge_provider_specific_keeps_existing_on_nonobject_next() {
    // Corpus row: mergeProviderSpecificData({a:{b:c}}, "x") -> {a:{b:c}}
    assert_eq!(merge_provider_specific_data(&json!({"a": {"b": "c"}}), &json!("x")).unwrap(), json!({"a": {"b": "c"}}));
}
