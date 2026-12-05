//! Replay the rust-anything recorded corpus (`cases.jsonl`, 338 cases
//! generated against the JS original) through the typed API.
//!
//! Cases whose arguments or expected result contain rust-anything wire
//! markers (`{"$undefined":…}`, `{"$num":…}`, `{"$bigint":…}`, `{"$date":…}`,
//! `{"$utf16":…}`, `{"$map":…}`, `{"$set":…}`, `{"$bytes":…}`, `{"$buffer":…}`,
//! `{"$aliasproto":…}`) are skipped and counted, not failed: the typed API
//! treats markers as ordinary JSON objects (documented divergence — see
//! `src/lib.rs`). Everything representable must match the recorded
//! output exactly.

use clineenvelope_rs::unwrap_cline_envelope;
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
        assert_eq!(case["fn"], "unwrapClineEnvelope");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 2);
        let expected = &case["ok"];

        if contains_marker(&args[0]) || contains_marker(&args[1]) || contains_marker(expected) {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        let actual = unwrap_cline_envelope(&args[0], &args[1]);
        if actual != *expected {
            mismatches += 1;
            eprintln!(
                "MISMATCH args={:?} expected={expected} got={actual}",
                args
            );
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed > 0, "no recorded cases replayed");
}
