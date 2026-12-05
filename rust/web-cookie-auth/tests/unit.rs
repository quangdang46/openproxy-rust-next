//! Typed domain tests for the web-cookie-auth API.

use serde_json::{Value, json};
use webcookieauth_rs::{
    Error, SessionIterable, build_grok_cookie_header, extract_cookie_value,
    normalize_cookie_header_input, normalize_session_cookie_header,
    normalize_session_cookie_headers, parse_json_cookies_to_header, strip_cookie_input_prefix,
    to_playwright_cookies,
};

fn s(v: &str) -> Value {
    Value::String(v.into())
}

#[test]
fn strip_prefixes_in_order_and_trims() {
    assert_eq!(
        strip_cookie_input_prefix(&s("  Bearer cookie: a=b  ")).unwrap(),
        "a=b"
    );
    assert_eq!(
        strip_cookie_input_prefix(&s("bearerx=y")).unwrap(),
        "bearerx=y"
    );
    assert_eq!(
        strip_cookie_input_prefix(&s("cookie : a=b")).unwrap(),
        "cookie : a=b"
    );
    assert_eq!(
        strip_cookie_input_prefix(&s("\u{FEFF}x\u{FEFF}")).unwrap(),
        "x"
    );
    // U+0085 is not JS-whitespace: it survives.
    assert_eq!(
        strip_cookie_input_prefix(&s("\u{85}x\u{85}")).unwrap(),
        "\u{85}x\u{85}"
    );
    assert_eq!(strip_cookie_input_prefix(&Value::Null).unwrap(), "");
    assert_eq!(
        strip_cookie_input_prefix(&json!([1])),
        Err(Error::TrimNotAFunction)
    );
}

#[test]
fn json_cookie_parsing_validates_entries() {
    let raw = s(r#"[{"name":"a","value":"1"},{"name":"b","value":""}]"#);
    assert_eq!(
        parse_json_cookies_to_header(&raw).unwrap().to_value(),
        s("a=1; b=")
    );
    assert!(
        parse_json_cookies_to_header(&s("[bad"))
            .unwrap()
            .is_not_json()
    );
    assert_eq!(
        parse_json_cookies_to_header(&s("{\"cookies\":[{\"name\":\"a\",\"value\":\"b\"}]}"))
            .unwrap()
            .to_value(),
        s("a=b")
    );
    assert_eq!(
        parse_json_cookies_to_header(&s("[null]")),
        Err(Error::InvalidCookieJson(
            0,
            webcookieauth_rs::InvalidCookie::ExpectedObject
        ))
    );
    assert_eq!(
        parse_json_cookies_to_header(&s(r#"[{"value":"v"}]"#)),
        Err(Error::InvalidCookieJson(
            0,
            webcookieauth_rs::InvalidCookie::MissingName
        ))
    );
    assert_eq!(
        parse_json_cookies_to_header(&s(r#"[{"name":"n"}]"#)),
        Err(Error::InvalidCookieJson(
            0,
            webcookieauth_rs::InvalidCookie::MissingValue
        ))
    );
}

#[test]
fn normalize_header_stringifies_without_throwing() {
    assert_eq!(
        normalize_cookie_header_input(&json!(["a", 1])).unwrap(),
        "a,1"
    );
    assert_eq!(normalize_cookie_header_input(&Value::Null).unwrap(), "");
    assert_eq!(
        normalize_cookie_header_input(&s("Cookie: [{\"name\":\"a\",\"value\":\"b\"}]")).unwrap(),
        "a=b"
    );
    assert_eq!(
        normalize_cookie_header_input(&s("{bad")),
        Err(Error::InvalidCookieJsonHeader)
    );
}

#[test]
fn normalize_session_header_defaults_and_json() {
    assert_eq!(
        normalize_session_cookie_header(&s("x"), &s("sess")).unwrap(),
        "sess=x"
    );
    assert_eq!(
        normalize_session_cookie_header(&s("a=b"), &s("sess")).unwrap(),
        "a=b"
    );
    assert_eq!(
        normalize_session_cookie_header(&s("[{\"name\":\"a\",\"value\":\"1\"}]"), &s("sess"))
            .unwrap(),
        "a=1"
    );
    assert_eq!(
        normalize_session_cookie_header(&Value::Null, &s("sess")).unwrap(),
        ""
    );
    // `String(rawValue)` uses `||`-style falsiness in this export.
    assert_eq!(
        normalize_session_cookie_header(&s("x"), &json!(["a", 1])).unwrap(),
        "a,1=x"
    );
}

#[test]
fn playwright_host_cookie_domain_rules() {
    let out = to_playwright_cookies(
        &s("a=1; Path=/; Domain=x; __Host-h=v; Secure"),
        &s(".ex.com"),
    );
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].domain, s(".ex.com"));
    assert_eq!(out[1].domain, s("ex.com"));
    assert_eq!(out[0].path, "/");
    assert!(out[0].secure);
    // `defaultDomain` is forwarded verbatim for non-`__Host-` cookies.
    let out = to_playwright_cookies(&s("a=b"), &Value::Null);
    assert_eq!(out[0].domain, Value::Null);
    // Empty names/values and attribute names are skipped.
    let out = to_playwright_cookies(&s("a=; b==c; =x; c"), &s("d"));
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].name, "b");
    assert_eq!(out[0].value, "=c");
}

#[test]
fn extract_value_bare_and_blob_paths() {
    assert_eq!(
        extract_cookie_value(&s("token"), &s("anything")).unwrap(),
        "token"
    );
    assert_eq!(
        extract_cookie_value(&s("sso=abc"), &s("sso")).unwrap(),
        "abc"
    );
    assert_eq!(
        extract_cookie_value(&s("foo=1;  sso=abc  ;bar=2"), &s("sso")).unwrap(),
        "abc"
    );
    assert_eq!(
        extract_cookie_value(&s("foo=1;sso=abc"), &s("sso")).unwrap(),
        "abc"
    );
    assert_eq!(extract_cookie_value(&s("sso="), &s("sso")).unwrap(), "");
    assert_eq!(
        extract_cookie_value(&s("a=sso=b"), &s("sso")).unwrap(),
        "a=sso=b"
    );
    // No `;` in the value → no `cookieName.replace` call, no TypeError.
    assert_eq!(
        extract_cookie_value(&s("sso=v"), &Value::Null).unwrap(),
        "sso=v"
    );
    assert_eq!(
        extract_cookie_value(&s("a;b"), &Value::Null),
        Err(Error::Replace(
            "Cannot read properties of null (reading 'replace')"
        ))
    );
}

#[test]
fn grok_header_forwards_real_pairs_only() {
    assert_eq!(
        build_grok_cookie_header(&s("sso=t; sso-rw=r; cf_clearance=c; __cf_bm=b; z=1")).unwrap(),
        "sso=t; sso-rw=r; cf_clearance=c; __cf_bm=b"
    );
    assert_eq!(
        build_grok_cookie_header(&s("other=sso-rw=x; sso=t")).unwrap(),
        "sso=t"
    );
    assert_eq!(build_grok_cookie_header(&s("x=1")).unwrap(), "sso=x=1");
    assert_eq!(
        build_grok_cookie_header(&s("sso=t;sso-rw=")).unwrap(),
        "sso=t"
    );
}

#[test]
fn session_headers_iteration_and_dedup() {
    let array = json!(["a", "a", "b", 1]);
    let iter = SessionIterable::from_value(&array).unwrap();
    assert_eq!(
        normalize_session_cookie_headers(&iter, &s("N")).unwrap(),
        vec!["N=a", "N=b"]
    );
    // A string iterates code points, including surrogate pairs.
    let two = s("ab");
    let iter = SessionIterable::from_value(&two).unwrap();
    assert_eq!(
        normalize_session_cookie_headers(&iter, &s("N")).unwrap(),
        vec!["N=a", "N=b"]
    );
    let emoji = s("\u{1F600}");
    let iter = SessionIterable::from_value(&emoji).unwrap();
    assert_eq!(
        normalize_session_cookie_headers(&iter, &s("N")).unwrap(),
        vec!["N=\u{1F600}"]
    );
    // Map/typed-array iterables yield non-strings, which are skipped.
    let map = json!({"$map": [["k", "v"]]});
    let iter = SessionIterable::from_value(&map).unwrap();
    assert!(
        normalize_session_cookie_headers(&iter, &s("N"))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        SessionIterable::from_value(&json!({})),
        Err(Error::NotIterable)
    );
}

#[test]
fn number_coercion_matches_v8_for_large_and_small_values() {
    assert_eq!(
        normalize_cookie_header_input(&json!([1e20])).unwrap(),
        "100000000000000000000"
    );
    assert_eq!(
        normalize_cookie_header_input(&json!([1e-7])).unwrap(),
        "1e-7"
    );
    assert_eq!(normalize_cookie_header_input(&json!([-0.0])).unwrap(), "0");
}
