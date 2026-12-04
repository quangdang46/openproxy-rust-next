//! Replay the rust-anything recorded corpus (`cases.jsonl`, 48 cases
//! generated against the JS original) through the typed API.
//!
//! - `validateMicrosoftTokenEndpoint`: string args → `Some(&str)`;
//!   non-string args are the JS `normalize_string` → `""` →
//!   `"token_endpoint is required"` path — replayed as `None`.
//! - `normalizeScope`: string → `ScopeInput::Single`; array →
//!   `ScopeInput::Multiple` over the string elements (non-string
//!   elements coerce to `""` and drop — equivalent); any other scalar
//!   → `Single("")`.
//! - `decodeJwtPayload`: string → `Some(&str)`; non-string → `None`
//!   (JS `null`).
//! - `normalizeKiroExternalIdpAuth`: `&Value` verbatim; expected
//!   errors compare the `Err` string, expected `ok` compares
//!   `to_value()` (the corpus has only error cases for this fn).
//! - Wire markers anywhere in args/expected skip the case.

use kiroexternalidp_rs::{
    ScopeInput, decode_jwt_payload, normalize_kiro_external_idp_auth, normalize_scope,
    validate_microsoft_token_endpoint,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
    "$aliasproto",
];

fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
    })
}

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if is_marker(v) {
                return true;
            }
            o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
        _ => false,
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().unwrap();
        let args = case["args"].as_array().expect("args array");
        assert!(case.get("error").is_some() || case.get("ok").is_some());
        if args.iter().any(contains_marker) || contains_marker(&case["ok"]) {
            skipped_marker += 1;
            continue;
        }
        let expected_err = case["error"].as_str().map(str::to_string);

        replayed += 1;
        match f {
            "validateMicrosoftTokenEndpoint" => {
                // Non-string → JS `""` → required error; string → Some.
                let arg = args[0].as_str();
                let actual = validate_microsoft_token_endpoint(arg);
                match (&actual, &expected_err) {
                    (Ok(v), None) if &Value::String(v.clone()) == &case["ok"] => {}
                    (Err(e), Some(x)) if e == x => {}
                    _ => {
                        mismatches += 1;
                        eprintln!("MISMATCH {f} args={args:?} expected={case} got={actual:?}");
                    }
                }
            }
            "normalizeScope" => {
                // JS never throws here; every case is an `ok` string.
                let actual = match args[0].as_array() {
                    Some(a) => {
                        let items: Vec<&str> =
                            a.iter().filter_map(Value::as_str).collect();
                        normalize_scope(ScopeInput::Multiple(&items))
                    }
                    // String → Single; every other scalar → JS
                    // `normalize_string` → `""` → `Single("")`.
                    None => normalize_scope(ScopeInput::Single(
                        args[0].as_str().unwrap_or(""),
                    )),
                };
                let expected = case["ok"].as_str().expect("string result");
                if actual != expected {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} expected={expected:?} got={actual:?}");
                }
            }
            "decodeJwtPayload" => {
                let actual = decode_jwt_payload(args[0].as_str());
                let expected = case["ok"].clone();
                let ok = match (&actual, &expected) {
                    (Some(v), e) if v == e => true,
                    (None, Value::Null) => true,
                    _ => false,
                };
                if !ok {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} expected={expected} got={actual:?}");
                }
            }
            "normalizeKiroExternalIdpAuth" => {
                let actual = normalize_kiro_external_idp_auth(&args[0]);
                match (&actual, &expected_err) {
                    (Ok(auth), None) if auth.to_value() == case["ok"] => {}
                    (Err(e), Some(x)) if e == x => {}
                    _ => {
                        mismatches += 1;
                        eprintln!("MISMATCH {f} args={args:?} expected={case} got={actual:?}");
                    }
                }
            }
            other => panic!("unexpected fn {other}"),
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed >= 30, "only {replayed} cases replayed");
}
