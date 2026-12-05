//! Replay the rust-anything recorded corpus (`cases.jsonl`, 88 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is `build_image_prompt(&Value, &Value) -> String`.
//! Every recorded arg is plain JSON (strings, numbers, bools, null,
//! arrays, objects — no wire markers in this corpus), so all cases
//! replay. JS `undefined` is recorded as `{"$undefined":true}`; if it
//! appears it is treated as a plain object (documented divergence) —
//! flagged below if a mismatch results.

use serde_json::Value;
use gemini_web::build_image_prompt;

const CASES: &str = include_str!("../cases.jsonl");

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
        if args.len() < 2 {
            skipped += 1;
            continue;
        }
        let Some(expected) = case.get("ok").and_then(Value::as_str) else {
            skipped += 1; // recorded JS throw
            continue;
        };
        replayed += 1;
        let got = build_image_prompt(&args[0], &args[1]);
        if got != expected {
            mismatches.push(format!("{case}\n  got {got:?}, want {expected:?}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 80, "only {replayed} cases replayed");
}
