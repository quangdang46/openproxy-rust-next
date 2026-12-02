//! Replay the rust-anything recorded corpus (`cases.jsonl`, 521 cases
//! generated against the JS original) through the typed API.
//!
//! `buildErrorBody(statusCode, message)` — both args plain JSON. Args
//! containing wire markers (`$num`, `$utf16`, …) are unrepresentable in
//! the typed API and skipped — the corpus's 100 `$num` status-code cases
//! (NaN/±0/±Infinity) are all in this class.

use error_rs::build_error_body;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` (or a nested value) is a single-key wire-marker object.
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            o.keys().any(|k| k.starts_with('$')) || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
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
        let (Some(status), Some(message), Some(expected)) =
            (args.first(), args.get(1), case.get("ok"))
        else {
            skipped += 1;
            continue;
        };
        if case.get("error").is_some() || f != "buildErrorBody" {
            skipped += 1;
            continue;
        }
        if has_marker(status) || has_marker(message) {
            skipped += 1;
            continue;
        }

        ran += 1;
        let actual = build_error_body(status, message).to_value();
        if actual != *expected {
            mismatches.push(format!(
                "args={args:?}: expected {}, got {}",
                expected, actual
            ));
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 410, "only {ran} recorded cases replayed");
}
