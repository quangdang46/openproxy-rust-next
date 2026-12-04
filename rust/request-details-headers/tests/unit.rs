//! Hand-written typed tests for `sanitize_headers` covering the
//! semantics of `sanitizeHeaders` in
//! `src/lib/db/repos/requestDetailsRepo.js:56-66`. The 33-case recorded
//! corpus replay lives in `tests/recorded.rs`.

use request_details_headers::sanitize_headers;
use serde_json::{Value, json};

#[test]
fn non_object_and_falsy_inputs_yield_empty_object() {
    // {"$function":"f"} is NOT a known marker for this port — it spreads
    // as an ordinary object (covered by `unknown_marker_shaped_object_passes_through`).
    for v in [
        Value::Null,
        json!(false),
        json!(0),
        json!(""),
        json!("headers"),
        json!(1),
        json!({"$undefined": true}),
        json!({"$num": "NaN"}),
        json!({"$date": "2020-01-01T00:00:00.000Z"}),
        json!({"$map": [["a", 1]]}),
    ] {
        assert_eq!(sanitize_headers(v).unwrap(), json!({}));
    }
}

#[test]
fn strips_sensitive_keys_case_insensitive_substring() {
    let out = sanitize_headers(json!({
        "Content-Type": "application/json",
        "Authorization": "Bearer sk-secret",
        "X-Api-Key": "key123",
        "Cookie": "session=abc",
        "X-Custom-Token": "tok",
        "Accept": "*/*",
        "x-api-key-extra": "e",
        "APIKEY": "k", // "apikey" does NOT contain "api-key" → kept
        "kept": "v"
    }))
    .unwrap();
    assert_eq!(
        out,
        json!({
            "Content-Type": "application/json",
            "Accept": "*/*",
            "APIKEY": "k",
            "kept": "v"
        })
    );
}

#[test]
fn substring_match_hits_partial_names() {
    // `includes`, not equality: "www-authenticate" survives (no needle),
    // "authorization2"/"TOKENIZE"/"api-key-id" are dropped.
    let out = sanitize_headers(json!({
        "www-authenticate": "w",
        "authorization2": "a2",
        "TOKENIZE": "t",
        "api-key-id": "a",
        "kept": "v"
    }))
    .unwrap();
    assert_eq!(out, json!({"www-authenticate": "w", "kept": "v"}));
}

#[test]
fn nested_objects_are_not_recursed() {
    // Only top-level keys are filtered; a nested "token" key survives.
    let out = sanitize_headers(json!({
        "nested": {"token": "inner", "ok": 1}
    }))
    .unwrap();
    assert_eq!(out, json!({"nested": {"token": "inner", "ok": 1}}));
}

#[test]
fn arrays_spread_to_index_keys() {
    let out = sanitize_headers(json!(["a", "b"])).unwrap();
    assert_eq!(out, json!({"0": "a", "1": "b"}));
}

#[test]
fn byte_array_markers_spread_to_index_props() {
    // $bytes/$buffer revive as Uint8Array/Buffer → {...u8} gives index props.
    let out = sanitize_headers(json!({"$bytes": [65, 66, 67]})).unwrap();
    assert_eq!(out, json!({"0": 65, "1": 66, "2": 67}));
    let out = sanitize_headers(json!({"$buffer": [1, 2, 3]})).unwrap();
    assert_eq!(out, json!({"0": 1, "1": 2, "2": 3}));
}

#[test]
fn canonical_key_order_indices_first() {
    // JS Object.keys order: array-index keys ascending, then insertion
    // order — even though serde_json preserve_order keeps input order.
    let out = sanitize_headers(json!({
        "b": 1, "10": "ten", "2": "two", "a": 3, "01": "zeroone"
    }))
    .unwrap();
    let keys: Vec<&str> = out
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    // "2" and "10" are array indices → first, numerically; "01" is not a
    // canonical index (leading zero) → insertion-order group.
    assert_eq!(keys, vec!["2", "10", "b", "a", "01"]);
}

#[test]
fn unknown_marker_shaped_object_passes_through() {
    // {"$function":"f"} is not a known marker → ordinary object → kept.
    let out = sanitize_headers(json!({"$function": "f"})).unwrap();
    assert_eq!(out, json!({"$function": "f"}));
}

#[test]
fn missing_argument_is_undefined_marker() {
    // JS `sanitizeHeaders(undefined)` → {} (falsy). The wire marker is
    // how `undefined` crosses; a direct Value has no undefined, so the
    // recorded {"$undefined":true} arg covers it (see recorded.rs).
    assert_eq!(sanitize_headers(Value::Null).unwrap(), json!({}));
}
