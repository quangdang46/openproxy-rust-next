//! Typed unit tests for muse-web.

use muse_web::{
    attach_file_script, cookie_header_of, fetch_as_base64_script, fill_input_script,
    missing_session_cookies, parse_cookie_pairs, to_muse_cookies,
};
use serde_json::json;

#[test]
fn script_builders_embed_json() {
    let s = fill_input_script(&json!("hi")).unwrap();
    assert!(s.contains("setter.call(ta, \"hi\")"));
    let s = attach_file_script(&json!("QUJD"), &json!("text/plain"), &json!("a.txt")).unwrap();
    assert!(s.contains("atob(\"QUJD\")"));
    assert!(s.contains("\"a.txt\""));
    assert!(s.contains("\"text/plain\""));
    let s = fetch_as_base64_script(&json!("https://x/y")).unwrap();
    assert!(s.contains("fetch(\"https://x/y\")"));
    // undefined → literal `undefined` text (JS template rendering).
    let s = fetch_as_base64_script(&json!({"$undefined": true})).unwrap();
    assert!(s.contains("fetch(undefined)"));
}

#[test]
fn cookie_pairs_parse() {
    let pairs = parse_cookie_pairs(&json!("a=1; b = two ; Path=/; Secure; c=3")).unwrap();
    let arr = pairs.as_array().unwrap();
    // Path/Secure attributes dropped; order preserved.
    let names: Vec<&str> = arr
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["a", "b", "c"]);
    assert_eq!(arr[1]["value"], json!("two"));
    // Falsy raw → empty.
    assert_eq!(
        parse_cookie_pairs(&json!("")).unwrap(),
        json!([])
    );
}

#[test]
fn cookie_header_roundtrip() {
    let pairs = parse_cookie_pairs(&json!("a=1; b=2")).unwrap();
    assert_eq!(cookie_header_of(&pairs).unwrap(), "a=1; b=2");
    // Non-array receiver → JS TypeError message (no prefix).
    let err = cookie_header_of(&json!("x")).unwrap_err();
    assert_eq!(err, "pairs.filter is not a function");
    let err = cookie_header_of(&json!(null)).unwrap_err();
    assert_eq!(err, "Cannot read properties of null (reading 'filter')");
}

#[test]
fn missing_and_to_muse() {
    let pairs = parse_cookie_pairs(&json!("hatch_sess=s1; other=o")).unwrap();
    let missing = missing_session_cookies(&pairs).unwrap();
    assert!(!missing.contains(&"hatch_sess".to_string()));
    assert!(missing.contains(&"hatch_gw".to_string()));
    let cookies = to_muse_cookies(&json!("a=1")).unwrap();
    let c = &cookies.as_array().unwrap()[0];
    assert_eq!(c["name"], json!("a"));
    assert_eq!(c["domain"], json!(".muse.ai"));
    assert_eq!(c["sameSite"], json!("Lax"));
    assert_eq!(c["expires"], json!(-1));
}
