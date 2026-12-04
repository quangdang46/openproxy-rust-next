//! Domain unit tests for the web-cookie-auth exports.

use serde_json::{Value, json};
use webcookieauth_rs::{
    build_grok_cookie_header, extract_cookie_value, normalize_cookie_header_input,
    normalize_session_cookie_header, normalize_session_cookie_headers,
    parse_json_cookies_to_header, strip_cookie_input_prefix, to_playwright_cookies,
};

#[test]
fn strip_prefixes() {
    assert_eq!(
        strip_cookie_input_prefix(&json!("  Bearer abc=1  ")).unwrap(),
        json!("abc=1")
    );
    assert_eq!(
        strip_cookie_input_prefix(&json!("Cookie: a=1; b=2")).unwrap(),
        json!("a=1; b=2")
    );
    assert_eq!(strip_cookie_input_prefix(&json!("")).unwrap(), json!(""));
}

#[test]
fn parse_json_cookies() {
    let arr = json!([{"name": "a", "value": "1"}, {"name": "b", "value": "2"}]);
    assert_eq!(
        parse_json_cookies_to_header(&json!(arr.to_string())).unwrap(),
        json!("a=1; b=2")
    );
    // {cookies: [...]} wrapper
    let wrapped = json!({"cookies": [{"name": "x", "value": "y"}]});
    assert_eq!(
        parse_json_cookies_to_header(&json!(wrapped.to_string())).unwrap(),
        json!("x=y")
    );
    // not JSON / not cookie-shaped → null
    assert_eq!(parse_json_cookies_to_header(&json!("plain")).unwrap(), Value::Null);
    assert_eq!(
        parse_json_cookies_to_header(&json!("{}")).unwrap(),
        Value::Null
    );
    // malformed entry → error
    let bad = json!([{"name": "a"}]);
    let err = parse_json_cookies_to_header(&json!(bad.to_string())).unwrap_err();
    assert!(err.contains("missing required field 'value'"), "{err}");
}

#[test]
fn normalize_header_input() {
    assert_eq!(
        normalize_cookie_header_input(&json!("a=1; b=2")).unwrap(),
        json!("a=1; b=2")
    );
    // JSON array input → joined header
    let arr = json!([{"name": "a", "value": "1"}]);
    assert_eq!(
        normalize_cookie_header_input(&json!(arr.to_string())).unwrap(),
        json!("a=1")
    );
    // malformed JSON object → error
    let err = normalize_cookie_header_input(&json!("{bad")).unwrap_err();
    assert!(err.contains("Invalid cookie JSON"), "{err}");
}

#[test]
fn session_cookie_header_adds_name_prefix() {
    // bare value gets `name=` prepended using the default name
    let out = normalize_session_cookie_header(&json!("tok123"), &json!("session")).unwrap();
    assert_eq!(out, json!("session=tok123"));
    // already name=value stays
    let out2 = normalize_session_cookie_header(&json!("session=tok"), &json!("session")).unwrap();
    assert_eq!(out2, json!("session=tok"));
}

#[test]
fn playwright_cookies_shape() {
    let out = to_playwright_cookies(&json!("a=1; b=2"), &json!(".example.com")).unwrap();
    let arr = out.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["name"], json!("a"));
    assert_eq!(arr[0]["value"], json!("1"));
    assert_eq!(arr[0]["domain"], json!(".example.com")); // default_domain verbatim
    // `__Host-` cookies get the bare (dot-stripped) domain
    let out = to_playwright_cookies(&json!("__Host-session=tok"), &json!(".example.com")).unwrap();
    let arr = out.as_array().unwrap();
    assert_eq!(arr[0]["domain"], json!("example.com"));
}

#[test]
fn extract_value() {
    // multi-cookie header → regex extract by name
    assert_eq!(
        extract_cookie_value(&json!("a=1; session=tok; b=2"), &json!("session")).unwrap(),
        json!("tok")
    );
    // bare `name=value` input
    assert_eq!(
        extract_cookie_value(&json!("session=tok"), &json!("session")).unwrap(),
        json!("tok")
    );
    // bare value without name → returns input
    assert_eq!(
        extract_cookie_value(&json!("justavalue"), &json!("session")).unwrap(),
        json!("justavalue")
    );
}

#[test]
fn grok_header() {
    let out = build_grok_cookie_header(&json!("sso=SSO; sso-rw=RW; other=x")).unwrap();
    assert_eq!(out, json!("sso=SSO; sso-rw=RW"));
    // bare input is returned whole by extractCookieValue → becomes sso
    assert_eq!(build_grok_cookie_header(&json!("a=1")).unwrap(), json!("sso=a=1"));
    // cf_clearance joined in when present in raw input
    let out2 = build_grok_cookie_header(&json!("sso=S; cf_clearance=CF")).unwrap();
    assert_eq!(out2, json!("sso=S; cf_clearance=CF"));
}

#[test]
fn session_cookie_headers_iterates() {
    let out = normalize_session_cookie_headers(
        &json!(["tok1", "session=tok2"]),
        &json!("session"),
    )
    .unwrap();
    let arr = out.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0], json!("session=tok1"));
    assert_eq!(arr[1], json!("session=tok2"));
}
