//! Replay the rust-anything recorded corpus (`cases.jsonl`, 275 cases
//! generated against the JS original) through the typed API.
//!
//! - `raw` must be a JS string — the typed API takes `&str`; the 220
//!   non-string cases are the JS `raw.trim is not a function` /
//!   `Cannot read properties of …` throws and are skipped + counted.
//! - `cookieName` (arg 2 of `normalizeGeminiCookieInput`) is coerced
//!   with JS `String(v)` semantics for plain JSON (`undefined` marker →
//!   `None`/default; `null`→`"null"`, numbers via V8-exact
//!   `js_bridge::js::number_to_string`, arrays `,`-joined, objects
//!   `"[object Object]"`).
//! - Expected `null` results map to `None`; wire markers anywhere in
//!   the args skip the case.

use geminicookies_rs::{normalize_gemini_cookie_input, normalize_gemini_validation_cookie};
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

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// `String(v)` for plain JSON values (markers handled by callers).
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

/// cookieName arg → `Option<String>`: absent/`undefined` → `None` (JS
/// default parameter), anything else → `Some(String(v))`.
fn cookie_name_arg(v: Option<&Value>) -> Option<String> {
    match v {
        None => None,
        Some(v) if is_undef_marker(v) => None,
        Some(v) => Some(js_to_string(v)),
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_nonstring = 0usize;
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

        // `raw` must be a JS string — every non-string (incl. a
        // missing/`undefined` arg) is a recorded `raw.trim` TypeError,
        // unrepresentable in the `&str` API.
        let Some(Value::String(raw)) = args.first() else {
            skipped_nonstring += 1;
            continue;
        };
        // cookieName: `$undefined` → default (legal); any other wire
        // marker skips the case.
        if let Some(cn) = args.get(1)
            && contains_marker(cn)
            && !is_undef_marker(cn)
        {
            skipped_marker += 1;
            continue;
        }

        match f {
            "normalizeGeminiCookieInput" => {
                assert!(args.len() <= 2);
                let cn = cookie_name_arg(args.get(1));
                replayed += 1;
                let actual = normalize_gemini_cookie_input(raw, cn.as_deref());
                let expected_str = expected.as_str().expect("string result");
                if actual != expected_str {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} expected={expected_str:?} got={actual:?}");
                }
            }
            "normalizeGeminiValidationCookie" => {
                assert_eq!(args.len(), 1);
                replayed += 1;
                let actual = normalize_gemini_validation_cookie(raw);
                let ok = match (&actual, expected) {
                    (Some(s), Value::String(e)) => s == e,
                    (None, e) if e.is_null() => true,
                    _ => false,
                };
                if !ok {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} arg={raw:?} expected={expected} got={actual:?}");
                }
            }
            other => panic!("unexpected fn {other}"),
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_nonstring={skipped_nonstring} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed >= 50, "only {replayed} cases replayed");
}
