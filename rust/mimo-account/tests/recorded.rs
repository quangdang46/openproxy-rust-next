//! Replay the rust-anything recorded corpus (`cases.jsonl`, 25 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API takes `Option<&Value>` for `providerSpecificData`.
//! Non-object JS inputs have no `.region` → SGP; the harness maps them to
//! `Some(&value)` anyway because `Value::get("region")` on non-objects
//! already returns `None` — identical semantics. Wire-marker objects
//! (`$undefined`, …) are skipped.

use mimo_account::resolve_mimo_server_base;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn contains_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(contains_marker)
        })
        || v.as_array().is_some_and(|a| a.iter().any(contains_marker))
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        // `args` may be empty (JS default parameter `= null`).
        let arg = args.first();
        let Some(expected) = case.get("ok").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let input = match arg {
            None | Some(Value::Null) => None,
            Some(v) if contains_marker(v) => {
                skipped += 1;
                continue;
            }
            Some(v) => Some(v.clone()),
        };
        replayed += 1;
        let actual = resolve_mimo_server_base(input.as_ref());
        if actual != expected {
            mismatches.push(format!("{case} → got {actual}, want {expected}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 20, "only {replayed} cases replayed");
}
