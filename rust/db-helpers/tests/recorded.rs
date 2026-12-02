//! Replay the rust-anything recorded corpus (`cases.jsonl`, 127 cases
//! generated against the JS original) through the typed API.
//!
//! Args are plain JSON plus `$undefined` markers, which the typed API
//! models as `Option::None` for the optional `fallback` parameter (the
//! only marker shape in the corpus — all 9 replay identically). Any other
//! wire marker is unrepresentable and the case is skipped.

use helpers_rs::{parse_json, strip_null_bytes, stringify_json};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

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
        let (Some(first), Some(expected)) = (args.first(), case.get("ok")) else {
            skipped += 1;
            continue;
        };

        // `{$undefined: true}` in the optional fallback slot → None.
        let fallback = args
            .get(1)
            .filter(|fb| marker(fb, "$undefined").is_none());
        let fallback_owned;
        let fallback = match fallback {
            Some(v) => {
                fallback_owned = v.clone();
                Some(&fallback_owned)
            }
            None => None,
        };

        let actual = match f {
            "parseJson" => {
                if has_marker(first) {
                    skipped += 1;
                    continue;
                }
                parse_json(first, fallback)
            }
            "stringifyJson" => {
                if has_marker(first) {
                    skipped += 1;
                    continue;
                }
                Value::String(stringify_json(first))
            }
            "stripNullBytes" => {
                if has_marker(first) {
                    skipped += 1;
                    continue;
                }
                strip_null_bytes(first)
            }
            _ => {
                skipped += 1;
                mismatches.push(format!("unknown fn {f:?}"));
                continue;
            }
        };

        // `ok` is the JS result value; `undefined` results recorded as
        // null, which matches the typed API's Null/None modeling.
        // stringifyJson's `ok` is the JSON text as a JS string — the
        // typed API returns that same string.
        if actual == *expected {
            ran += 1;
        } else {
            mismatches.push(format!(
                "{f} args={:?}: expected {}, got {}",
                args, expected, actual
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
    assert!(ran >= 120, "only {ran} recorded cases replayed");
}
