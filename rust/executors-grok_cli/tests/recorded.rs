//! Replay the rust-anything recorded corpus (`cases.jsonl`, 56 cases
//! generated against the JS original) through the typed API.
//!
//! The corpus contains zero wire-marker cases (`$undefined`, `$num`, …)
//! — verified at authoring time — but the marker check is kept for
//! safety: the typed API treats markers as ordinary objects (documented
//! divergence in `src/lib.rs`).

use executors_grok_cli::{
    count_grok_cli_user_turns, normalize_grok_cli_effort, normalize_grok_cli_input,
};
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
        let fn_name = case["fn"].as_str().unwrap_or("");
        let args = case["args"].as_array().expect("args array").clone();

        if args.iter().any(contains_marker) || case.get("ok").is_some_and(contains_marker) {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        let actual: Value = match fn_name {
            "countGrokCliUserTurns" => Value::from(count_grok_cli_user_turns(&args[0])),
            "normalizeGrokCliEffort" => Value::String(normalize_grok_cli_effort(&args[0])),
            "normalizeGrokCliInput" => match normalize_grok_cli_input(&args[0]) {
                Ok(v) => v,
                Err(e) => {
                    mismatches += 1;
                    eprintln!("MISMATCH fn={fn_name} args={args:?} unexpected error {e}");
                    continue;
                }
            },
            other => {
                mismatches += 1;
                eprintln!("UNKNOWN fn {other}");
                continue;
            }
        };

        let expected = &case["ok"];
        if actual != *expected {
            mismatches += 1;
            eprintln!("MISMATCH fn={fn_name} args={args:?} expected={expected} got={actual}");
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed > 0, "no recorded cases replayed");
}
