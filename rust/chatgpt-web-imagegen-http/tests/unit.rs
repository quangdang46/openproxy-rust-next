//! Hand-written tests for `cookie_header` — the typed `(name, value)`
//! pair form — plus the wire-`Value` form that keeps the JS
//! truthiness/`typeof` filtering.

use chatgpt_web_imagegen_http::{cookie_header, cookie_header_from_value, port};
use serde_json::json;

#[test]
fn joins_pairs() {
    let cookies = vec![
        ("session".to_string(), "abc".to_string()),
        ("csrf".to_string(), "xyz".to_string()),
    ];
    assert_eq!(cookie_header(&cookies), "session=abc; csrf=xyz");
    assert_eq!(cookie_header(&[]), "");
}

#[test]
fn value_form_filters_like_js() {
    // cookies must be an array; name must be truthy; value must be a
    // string. Non-conforming entries are skipped.
    let state = json!({
        "cookies": [
            {"name": "a", "value": "1"},
            {"name": "", "value": "skip-empty-name"},
            {"name": "b", "value": 42},
            {"name": "c"},
            {"name": "d", "value": "ok"},
            null,
            "not-an-object"
        ]
    });
    let got = cookie_header_from_value(&state).unwrap();
    assert_eq!(got, "a=1; d=ok");
    // non-array / missing cookies -> ""
    assert_eq!(cookie_header_from_value(&json!({})).unwrap(), "");
    assert_eq!(
        cookie_header_from_value(&json!({"cookies": "nope"})).unwrap(),
        ""
    );
    // name coerced via String(): a numeric name becomes its digits.
    let state = json!({"cookies": [{"name": 7, "value": "v"}]});
    assert_eq!(cookie_header_from_value(&state).unwrap(), "7=v");
    // port round-trips the same result
    let v = port::cookie_header(state).unwrap();
    assert_eq!(v.as_str().unwrap(), "7=v");
}
