//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1 223 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is plain-JSON: wire-marker objects (`$undefined`,
//! `$num`, `$utf16`, …) are a transport encoding, not domain data. Cases
//! whose **arguments** contain markers are skipped — the JS original
//! would read them as `undefined`/non-finite/string-unit values the typed
//! API deliberately does not model. On the **expected** side, a field
//! whose value is exactly `{"$undefined":true}` records a JS `undefined`
//! own-property, which `JSON.stringify` drops — the decoder removes those
//! keys before comparing with [`CommandCodeModel::to_value`]. Any other
//! marker in the expected output skips the case.

use commandcodemodels_rs::parse_command_code_models;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
    "$aliasproto",
];

/// True when `v` (or a nested value) is a single-key wire-marker object.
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

/// `{"$undefined":true}` — the marker for a JS `undefined` value.
fn is_undef_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
    })
}

/// Drop object entries whose value is `{"$undefined":true}` (JS `undefined`
/// own-properties vanish under `JSON.stringify`), recursing. Returns `None`
/// when a non-`undefined` marker remains anywhere.
fn normalize_expected(v: &Value) -> Option<Value> {
    if is_undef_marker(v) {
        return None;
    }
    if contains_marker(v) {
        return None;
    }
    match v {
        Value::Object(o) => {
            let mut out = serde_json::Map::new();
            for (k, val) in o {
                match normalize_expected(val) {
                    Some(nv) => {
                        out.insert(k.clone(), nv);
                    }
                    // `undefined` own-property → key dropped by stringify.
                    None => {}
                }
            }
            Some(Value::Object(out))
        }
        Value::Array(a) => Some(Value::Array(
            a.iter().filter_map(normalize_expected).collect(),
        )),
        other => Some(other.clone()),
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_args = 0usize;
    let mut skipped_expected = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        assert_eq!(case["fn"], "parseCommandCodeModels");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 1);
        let expected = &case["ok"];

        if contains_marker(&args[0]) {
            skipped_args += 1;
            continue;
        }
        let Some(expected) = normalize_expected(expected) else {
            skipped_expected += 1;
            continue;
        };

        let actual: Vec<Value> = parse_command_code_models(&args[0])
            .iter()
            .map(|m| m.to_value())
            .collect();
        let actual = Value::Array(actual);

        replayed += 1;
        if actual != expected {
            mismatches += 1;
            eprintln!("MISMATCH args={args:?}\n  expected={expected}\n  actual  ={actual}");
        }
    }

    eprintln!("total={total} replayed={replayed} skipped_args={skipped_args} skipped_expected={skipped_expected} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    // ~440 non-marker cases exist; keep a floor so the harness can't decay.
    assert!(replayed >= 300, "only {replayed} cases replayed");
}
