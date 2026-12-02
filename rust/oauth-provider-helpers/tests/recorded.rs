//! Replay the rust-anything recorded corpus (`cases.jsonl`, 136 cases
//! generated against the JS original) through the typed API.
//!
//! Coverage notes:
//! - `validateXaiOAuthEndpoint` takes `(&str, &str)`; the harness
//!   reproduces the JS `String(v || "")` / `${field}` coercions for
//!   plain JSON (strings verbatim, `null`→`""`/`"null"`, bools,
//!   numbers via V8-exact `js_bridge::js::number_to_string`, arrays
//!   `,`-joined, objects `"[object Object]"`).
//! - The four token helpers take `&str`; JS non-string inputs return
//!   `undefined`/`null` deterministically without touching the token.
//!   Those cases are verified against the recorded sentinel
//!   (`{"$undefined":true}` / `null` / `{}`) and counted as
//!   `non_string`, not replayed through the typed API.
//! - Wire-marker objects anywhere in the args skip the case.

use providerhelpers_rs::{
    decode_jwt_payload, decode_xai_id_token_email, extract_codex_account_info,
    extract_email_from_access_token, validate_xai_o_auth_endpoint,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
    "$aliasproto",
];

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if o.len() == 1
                && o.keys()
                    .next()
                    .is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
            {
                return true;
            }
            o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
        _ => false,
    }
}

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// JS `String(v)` for plain JSON values (no markers — those cases are
/// skipped before this runs). `None` for shapes JS formats differently
/// than we can reproduce (none expected for plain JSON).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// `String(rawUrl || "")` for the endpoint validator's first arg.
fn js_string_or_empty(v: &Value) -> String {
    let truthy = match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    };
    if truthy {
        js_to_string(v)
    } else {
        String::new()
    }
}

/// Strip `{"$undefined":true}`-valued keys recursively (JS `undefined`
/// own-properties drop under `JSON.stringify`).
fn normalize_expected(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(
            o.iter()
                .filter(|(_, val)| !is_undef_marker(val))
                .map(|(k, val)| (k.clone(), normalize_expected(val)))
                .collect(),
        ),
        Value::Array(a) => Value::Array(a.iter().map(normalize_expected).collect()),
        other => other.clone(),
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut non_string = 0usize;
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
        let expected = &case["ok"];
        let error = case.get("error").and_then(Value::as_str);

        if args.iter().any(contains_marker) {
            skipped_marker += 1;
            continue;
        }

        match f {
            "validateXaiOAuthEndpoint" => {
                assert_eq!(args.len(), 2);
                let raw = js_string_or_empty(&args[0]);
                let field = js_to_string(&args[1]);
                match (validate_xai_o_auth_endpoint(&raw, &field), error) {
                    (Ok(url), None) => {
                        replayed += 1;
                        if &Value::String(url) != expected {
                            mismatches += 1;
                            eprintln!("MISMATCH {f} args={args:?} expected={expected} got ok");
                        }
                    }
                    (Err(msg), Some(err)) => {
                        replayed += 1;
                        if msg != err {
                            mismatches += 1;
                            eprintln!("MISMATCH {f} args={args:?} expected err={err} got={msg}");
                        }
                    }
                    (got, exp) => {
                        mismatches += 1;
                        eprintln!("MISMATCH {f} args={args:?} expected={expected} error={error:?} got={got:?}");
                        let _ = exp;
                    }
                }
            }
            "decodeJwtPayload" | "decodeXaiIdTokenEmail" | "extractEmailFromAccessToken"
            | "extractCodexAccountInfo" => {
                let arg = &args[0];
                if let Value::String(s) = arg {
                    replayed += 1;
                    match f {
                        "decodeJwtPayload" => {
                            let actual = decode_jwt_payload(s);
                            // JS `null` return covers both decode
                            // failure and a parsed `null` payload.
                            let ok = match (&actual, expected) {
                                (None, e) if e.is_null() => true,
                                (Some(v), e) => v == e,
                                (None, e) if is_undef_marker(e) => false,
                                _ => false,
                            };
                            if !ok {
                                mismatches += 1;
                                eprintln!("MISMATCH {f} arg={s:?} expected={expected} got={actual:?}");
                            }
                        }
                        "decodeXaiIdTokenEmail" => {
                            let actual = decode_xai_id_token_email(s);
                            let ok = match (&actual, expected) {
                                (None, e) if is_undef_marker(e) || e.is_null() => true,
                                (Some(v), e) => v == e,
                                _ => false,
                            };
                            if !ok {
                                mismatches += 1;
                                eprintln!("MISMATCH {f} arg={s:?} expected={expected} got={actual:?}");
                            }
                        }
                        "extractEmailFromAccessToken" => {
                            let actual = extract_email_from_access_token(s);
                            let ok = match (&actual, expected) {
                                (None, e) if is_undef_marker(e) || e.is_null() => true,
                                (Some(v), e) => v == e,
                                _ => false,
                            };
                            if !ok {
                                mismatches += 1;
                                eprintln!("MISMATCH {f} arg={s:?} expected={expected} got={actual:?}");
                            }
                        }
                        "extractCodexAccountInfo" => {
                            let actual = extract_codex_account_info(s).to_value();
                            let expected = normalize_expected(expected);
                            if actual != expected {
                                mismatches += 1;
                                eprintln!("MISMATCH {f} arg={s:?} expected={expected} got={actual}");
                            }
                        }
                        _ => unreachable!(),
                    }
                } else {
                    // JS non-string input → undefined/null/{} without
                    // touching the token; verify the recorded sentinel.
                    non_string += 1;
                    let sentinel_ok = match f {
                        "decodeJwtPayload" => expected.is_null(),
                        "extractCodexAccountInfo" => expected.as_object().is_some_and(|o| {
                            o.values().all(|v| is_undef_marker(v) || v.is_null())
                        }) || *expected == Value::Object(serde_json::Map::new()),
                        _ => is_undef_marker(expected) || expected.is_null(),
                    };
                    if !sentinel_ok {
                        mismatches += 1;
                        eprintln!("MISMATCH(non-string) {f} arg={arg} expected={expected}");
                    }
                }
            }
            other => panic!("unexpected fn {other}"),
        }
    }

    eprintln!(
        "total={total} replayed={replayed} non_string={non_string} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    // ~88 validate cases replay through the coercion harness.
    assert!(replayed >= 80, "only {replayed} cases replayed");
}
