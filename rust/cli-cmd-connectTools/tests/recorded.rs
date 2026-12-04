//! Replay the rust-anything recorded corpus (`cases.jsonl`, 12 cases
//! generated against the JS original) through the typed API.
//!
//! The recorder only emitted non-tool inputs (error paths) plus the
//! empty-list success, so coverage here is thin by construction —
//! `tests/unit.rs` covers the producing paths. Marker-bearing args are
//! skipped and counted (typed API treats wire markers as ordinary
//! objects — documented divergence).

use cli_cmd_connectTools::resolve_tools;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) {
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
        assert_eq!(case["fn"], "resolveTools");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 1);

        if contains_marker(&args[0]) || case.get("ok").is_some_and(contains_marker) {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        match resolve_tools(&args[0]) {
            Ok(tools) => {
                let actual = Value::Array(tools.iter().map(|t| t.to_value()).collect());
                let expected = &case["ok"];
                if actual != *expected {
                    mismatches += 1;
                    eprintln!("MISMATCH args={:?} expected={expected} got={actual}", args[0]);
                }
            }
            Err(e) => {
                if case.get("error").and_then(Value::as_str) != Some(e.as_str()) {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH args={:?} expected error={:?} got {e:?}",
                        args[0],
                        case.get("error")
                    );
                }
            }
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed > 0, "no recorded cases replayed");
}
