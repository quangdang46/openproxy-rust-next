//! Replay the rust-anything recorded corpus (`cases.jsonl`, 115 cases)
//! for `getVideoConfig` and `sanitizeSecrets` against the typed API.
//!
//! The corpus is shallow fuzz: 12 `getVideoConfig` cases all return
//! `null`; 103 `sanitizeSecrets` cases mostly exercise JS `String()`
//! coercion of non-string inputs. Those coercions and the wire-marker
//! `{"$undefined":true}` credentials are skipped and counted; `tests/unit.rs`
//! covers the producing paths and the documented divergences.

use serde_json::Value;
use video_core_rs::{SecretStrings, sanitize_text, video_config};

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined",
    "$num",
    "$bigint",
    "$date",
    "$utf16",
    "$map",
    "$set",
    "$bytes",
    "$buffer",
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
        let function = case["fn"].as_str().expect("fn name");
        assert!(matches!(function, "getVideoConfig" | "sanitizeSecrets"));
        let args = case["args"].as_array().expect("args array");
        let expected = &case["ok"];

        if args.iter().any(contains_marker)
            || args.iter().any(|v| !matches!(v, Value::String(_)))
            || (function == "sanitizeSecrets"
                && args.get(1).is_some_and(|v| !matches!(v, Value::String(_))))
        {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        let actual = match function {
            "getVideoConfig" => video_config(args[0].as_str().unwrap_or_default())
                .map(|c| c.to_value())
                .unwrap_or(Value::Null),
            _ => {
                let creds = args.get(1).and_then(Value::as_str).unwrap_or_default();
                let text = args[0].as_str().unwrap_or_default();
                Value::String(sanitize_text(
                    text,
                    &SecretStrings {
                        api_key: (!creds.is_empty()).then(|| creds.to_string()),
                        ..SecretStrings::default()
                    },
                ))
            }
        };
        if actual != *expected {
            mismatches += 1;
            eprintln!(
                "MISMATCH args={:?} expected={expected} got={actual}",
                args[0]
            );
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped_marker} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed + skipped_marker, total);
}
