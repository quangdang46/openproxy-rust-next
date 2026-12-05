//! Typed unit tests for oauth-providers.

use oauth_providers::{build_authorize_url, decrypt_callback, extract_json_path};
use serde_json::json;

#[test]
fn authorize_url_params() {
    unsafe { std::env::remove_var("MIMO_PLATFORM_URL") };
    let u = build_authorize_url("PK", "https://cb/x", None);
    assert_eq!(
        u,
        "https://platform.xiaomimimo.com/authorize?pk=PK&redirect_uri=https%3A%2F%2Fcb%2Fx&kn=mimocode"
    );
    // key_name appended only when non-empty.
    let u = build_authorize_url("PK", "R", Some("k n"));
    assert!(u.ends_with("&key_name=k+n"), "{u}");
    let u = build_authorize_url("PK", "R", Some(""));
    assert!(!u.contains("key_name"), "{u}");
    // Env override; empty falls back.
    unsafe { std::env::set_var("MIMO_PLATFORM_URL", "https://p.test") };
    assert!(build_authorize_url("PK", "R", None).starts_with("https://p.test/"));
    unsafe { std::env::set_var("MIMO_PLATFORM_URL", "") };
    assert!(build_authorize_url("PK", "R", None)
        .starts_with("https://platform.xiaomimimo.com/"));
    unsafe { std::env::remove_var("MIMO_PLATFORM_URL") };
}

#[test]
fn extract_json_path_walks() {
    let root = json!({"a": {"b": {"c": "  hit  "}}, "n": {"x": 42}});
    // paths: array of key-arrays.
    let paths = json!([["a", "b", "c"], ["n", "x"]]);
    // first path yields trimmed string.
    assert_eq!(
        extract_json_path(&root, &paths).unwrap(),
        json!("hit")
    );
    // number result → JS number string.
    let paths = json!([["n", "x"]]);
    assert_eq!(
        extract_json_path(&root, &paths).unwrap(),
        json!("42")
    );
    // no match → null.
    assert_eq!(
        extract_json_path(&root, &json!([["zzz"]])).unwrap(),
        json!(null)
    );
    // non-iterable paths → error (strings ARE iterable in JS).
    assert_eq!(
        extract_json_path(&root, &json!(42)).unwrap_err(),
        "paths is not iterable"
    );
    // a string path iterates its chars → lookup miss → null.
    assert_eq!(
        extract_json_path(&root, &json!("x")).unwrap(),
        json!(null)
    );
}

#[test]
fn decrypt_rejects_garbage() {
    // All corpus decryptCallback cases are errors; spot-check messages.
    let err = decrypt_callback(&json!(null), "AAAA").unwrap_err();
    assert!(err.starts_with("Encrypted payload too short"), "{err}");
    let err = decrypt_callback(&json!({"$undefined": true}), "AAAA").unwrap_err();
    assert!(err.contains("too short"), "{err}");
}
