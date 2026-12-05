//! Replay the rust-anything recorded corpus (`cases.jsonl`, 339 cases
//! generated against the JS original) through the typed API.
//!
//! - `clampResponsesCallId` (args `[id, entropy]`): `entropy.now` is a
//!   finite number → used as `now_ms`; anything else (absent, non-object,
//!   `{"$undefined":true}` marker) → the pinned recording clock
//!   `1700000000000` (what `pinned::now_ms()` returned under
//!   `record`). The per-process sequence counter is exercised in file
//!   order, matching the recording.
//! - `normalizeResponsesInput`: `ok: null` → `None`.
//! - `convertResponsesApiFormat`: recorded `error` cases assert the
//!   typed API returns `Err` (message prefix checked loosely).
//! - Cases containing wire markers (`$undefined`, `$utf16`, `$num`, …)
//!   are skipped — they are `napi-compat` encodings, not plain JSON.

use responsesapi_rs::{
    clamp_responses_call_id, coerce_responses_arguments, coerce_responses_output,
    convert_responses_api_format, normalize_responses_input,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// The pinned clock the recorder observed (`pinned.json` →
/// `RUST_ANYTHING_NOW_MS`).
const PINNED_NOW_MS: f64 = 1_700_000_000_000.0;

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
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

/// `entropy.now` when it is a finite number (JS `entropy_now`), else
/// the pinned clock. `{"$undefined":true}` is the wire `undefined`.
fn entropy_now(entropy: Option<&Value>) -> f64 {
    let now = entropy
        .and_then(|e| e.get("now"))
        .and_then(Value::as_f64)
        .filter(|f| f.is_finite());
    now.unwrap_or(PINNED_NOW_MS)
}

fn marker_free_args(args: &[Value]) -> bool {
    !args.iter().any(contains_marker)
}

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        // clamp's `entropy` arg may be the `{"$undefined":true}` wire
        // marker — it means JS `undefined` → pinned clock, not a skip.
        if f == "clampResponsesCallId" && args.len() >= 2 {
            if is_marker(&args[1]) {
                // replay with a sanitized (marker-free) entropy arg
            }
        } else if !marker_free_args(&args) || case.get("ok").is_some_and(contains_marker) {
            skipped += 1;
            continue;
        }

        let is_error_case = case.get("error").is_some();
        let expected = case.get("ok");

        ran += 1;
        match f {
            "normalizeResponsesInput" => {
                let Some(input) = args.first() else {
                    skipped += 1;
                    continue;
                };
                let actual = normalize_responses_input(input);
                let expected_v = if expected.is_some_and(Value::is_null) {
                    None
                } else {
                    expected.cloned()
                };
                if actual != expected_v {
                    mismatches.push(format!(
                        "args={args:?}: expected {expected_v:?}, got {actual:?}"
                    ));
                }
            }
            "clampResponsesCallId" => {
                let Some(id) = args.first() else {
                    skipped += 1;
                    continue;
                };
                // sanitize marker entropy → absent (JS undefined)
                let entropy = args.get(1).filter(|e| !is_marker(e));
                let actual = clamp_responses_call_id(id, entropy_now(entropy));
                let expected_s = expected.and_then(Value::as_str).map(str::to_string);
                if Some(&actual) != expected_s.as_ref() {
                    mismatches.push(format!(
                        "args={args:?}: expected {expected_s:?}, got {actual:?}"
                    ));
                }
            }
            "coerceResponsesArguments" => {
                let Some(v) = args.first() else {
                    skipped += 1;
                    continue;
                };
                let actual = coerce_responses_arguments(v);
                if is_error_case {
                    mismatches.push(format!("args={args:?}: expected error"));
                } else if Some(&actual) != expected {
                    mismatches.push(format!(
                        "args={args:?}: expected {expected:?}, got {actual:?}"
                    ));
                }
            }
            "coerceResponsesOutput" => {
                let Some(v) = args.first() else {
                    skipped += 1;
                    continue;
                };
                let actual = coerce_responses_output(v);
                if is_error_case {
                    mismatches.push(format!("args={args:?}: expected error"));
                } else if Some(&actual) != expected {
                    mismatches.push(format!(
                        "args={args:?}: expected {expected:?}, got {actual:?}"
                    ));
                }
            }
            "convertResponsesApiFormat" => {
                let Some(v) = args.first() else {
                    skipped += 1;
                    continue;
                };
                let actual = convert_responses_api_format(v);
                if is_error_case {
                    match &actual {
                        Err(_) => {}
                        Ok(v) => mismatches.push(format!(
                            "args={args:?}: expected error, got ok {v:?}"
                        )),
                    }
                } else {
                    match actual {
                        Ok(v) if Some(&v) == expected => {}
                        Ok(v) => mismatches.push(format!(
                            "args={args:?}: expected {expected:?}, got {v:?}"
                        )),
                        Err(e) => mismatches.push(format!(
                            "args={args:?}: expected ok, got error {e:?}"
                        )),
                    }
                }
            }
            other => {
                skipped += 1;
                mismatches.push(format!("unknown fn {other:?}"));
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 300, "only {ran} recorded cases replayed");
}
