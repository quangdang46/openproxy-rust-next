//! Typed domain tests for the Gemini cookie normalizers.

use geminicookies_rs::{
    DEFAULT_COOKIE_NAME, normalize_gemini_cookie_input,
    normalize_gemini_validation_cookie,
};

#[test]
fn bare_psid_gets_default_name() {
    assert_eq!(
        normalize_gemini_cookie_input("abc123", None),
        "__Secure-1PSID=abc123"
    );
    assert_eq!(DEFAULT_COOKIE_NAME, "__Secure-1PSID");
}

#[test]
fn custom_cookie_name() {
    assert_eq!(
        normalize_gemini_cookie_input("tok", Some("MY_COOKIE")),
        "MY_COOKIE=tok"
    );
}

#[test]
fn trims_js_whitespace_including_feff() {
    // U+FEFF is JS-trimmable; U+0085 is NOT (JS trim excludes it).
    assert_eq!(
        normalize_gemini_cookie_input("\u{feff} tok \u{a0}", None),
        "__Secure-1PSID=tok"
    );
    // NBSP inside stays.
    assert_eq!(
        normalize_gemini_cookie_input("a\u{a0}b", None),
        "__Secure-1PSID=a\u{a0}b"
    );
}

#[test]
fn empty_input() {
    assert_eq!(normalize_gemini_cookie_input("", None), "");
    assert_eq!(normalize_gemini_cookie_input("   ", None), "");
    assert_eq!(normalize_gemini_validation_cookie(""), None);
    assert_eq!(normalize_gemini_validation_cookie("  "), None);
}

#[test]
fn cookie_header_passthrough() {
    assert_eq!(
        normalize_gemini_cookie_input("a=b; c=d", None),
        "a=b; c=d"
    );
    // leading/trailing whitespace trimmed first.
    assert_eq!(
        normalize_gemini_cookie_input("  a=b  ", None),
        "a=b"
    );
}

#[test]
fn json_export_object() {
    let raw = r#"{"cookies":{"__Secure-1PSID":"  v  ","other":5,"empty":"  "}}"#;
    assert_eq!(
        normalize_gemini_cookie_input(raw, None),
        "__Secure-1PSID=v"
    );
    // without the `cookies` wrapper the object itself is walked.
    let raw = r#"{"__Secure-1PSID":"x","n":1}"#;
    assert_eq!(
        normalize_gemini_cookie_input(raw, None),
        "__Secure-1PSID=x"
    );
    // non-string / blank values skipped.
    let raw = r#"{"a":"  ","b":null,"c":" ok "}"#;
    assert_eq!(normalize_gemini_cookie_input(raw, None), "c=ok");
    // `cookies` non-object → whole object walked; the string leaf
    // "cookies" itself becomes a pair.
    let raw = r#"{"cookies":"nope","k":"v"}"#;
    assert_eq!(
        normalize_gemini_cookie_input(raw, None),
        "cookies=nope; k=v"
    );
    // malformed JSON starting with '{' → no pairs → falls through to
    // the bare-token wrap (no '=' present).
    assert_eq!(
        normalize_gemini_cookie_input("{bad", None),
        "__Secure-1PSID={bad"
    );
    // JSON with no usable pairs → "" joined → falls to '=' check.
    let raw = r#"{"a":1}"#;
    assert_eq!(
        normalize_gemini_cookie_input(raw, None),
        "__Secure-1PSID={\"a\":1}"
    );
}

#[test]
fn object_entries_index_key_ordering() {
    // canonical index keys sort numerically before other keys.
    let raw = r#"{"10":"ten","2":"two","b":"B","1":"one"}"#;
    assert_eq!(
        normalize_gemini_cookie_input(raw, None),
        "1=one; 2=two; 10=ten; b=B"
    );
    // "01" is not a canonical index → insertion order among rest.
    let raw = r#"{"01":"x","0":"zero"}"#;
    assert_eq!(
        normalize_gemini_cookie_input(raw, None),
        "0=zero; 01=x"
    );
}

#[test]
fn json_string_value_entries() {
    // a JSON string parses to an object only when it starts with '{';
    // plain strings never reach object_entries via this path.
    // Arrays inside `cookies` are not objects → root walked instead.
    let raw = r#"{"cookies":["a","b"],"k":"v"}"#;
    assert_eq!(normalize_gemini_cookie_input(raw, None), "k=v");
}

#[test]
fn validation_strips_cookie_prefix() {
    // "Cookie:" prefix, any case, JS \s* after it.
    assert_eq!(
        normalize_gemini_validation_cookie("Cookie: __Secure-1PSID=x; a=b"),
        Some("__Secure-1PSID=x; a=b".to_string())
    );
    assert_eq!(
        normalize_gemini_validation_cookie("cOoKiE:\u{feff}__Secure-1PSID=x"),
        Some("__Secure-1PSID=x".to_string())
    );
    // prefix only stripped at start; a PSID not at a `;` boundary does
    // not count for validation.
    assert_eq!(
        normalize_gemini_validation_cookie("xx Cookie: __Secure-1PSID=y"),
        None
    );
}

#[test]
fn validation_requires_psid() {
    assert_eq!(normalize_gemini_validation_cookie("a=b"), None);
    assert_eq!(
        normalize_gemini_validation_cookie("__Secure-1PSID="),
        None
    );
    assert_eq!(
        normalize_gemini_validation_cookie("__Secure-1PSID=  "),
        None
    );
    // case-insensitive PSID match; outer trim strips the trailing space.
    assert_eq!(
        normalize_gemini_validation_cookie("foo=1; __secure-1psid= v "),
        Some("foo=1; __secure-1psid= v".to_string())
    );
    // bare token → wrapped with default name → valid.
    assert_eq!(
        normalize_gemini_validation_cookie("baretoken"),
        Some("__Secure-1PSID=baretoken".to_string())
    );
    // JSON export → normalized pairs → validated.
    assert_eq!(
        normalize_gemini_validation_cookie(
            r#"{"cookies":{"__Secure-1PSID":"tok","x":1}}"#
        ),
        Some("__Secure-1PSID=tok".to_string())
    );
}
