//! Replay the rust-anything recorded corpus (`cases.jsonl`, 12 cases
//! generated against the JS original) through the typed API.
//!
//! The corpus mixes successful iterable inputs with `messages is not
//! iterable` throws. Marker-bearing inputs (none in this corpus) would be
//! skipped: the real API treats wire markers as ordinary JSON.

use executors_trae::flatten_query_value;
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
        assert_eq!(case["fn"], "flattenQuery");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 1);

        if contains_marker(&args[0]) {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        let actual = match flatten_query_value(&args[0]) {
            Ok(text) => Value::String(text),
            Err(message) => serde_json::json!({"error": message}),
        };
        let expected = case.get("ok").cloned().unwrap_or_else(|| {
            serde_json::json!({"error": case["error"].as_str().expect("error string")})
        });
        if actual != expected {
            mismatches += 1;
            eprintln!("MISMATCH args={} expected={expected} got={actual}", args[0]);
        }
    }

    eprintln!("total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed, total, "every recorded case should replay");
    assert!(replayed >= 12, "the corpus must not silently decay");
}
