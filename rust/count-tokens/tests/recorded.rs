//! Replay the rust-anything recorded corpus (`cases.jsonl`, 11 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is `estimate_anthropic_input_tokens(&Value) ->
//! Result<u64, String>`. Every recorded arg maps to a JSON value:
//! `{"$undefined":true}` (the JS default-arg case) is a plain object to
//! the typed API and counts 0 — matching the recorded `ok: 0`. The
//! `null` arg is the recorded JS throw (`error` field) → assert `Err`.
//! Recorded `ok` numbers compare as u64.

use serde_json::Value;
use count_tokens::estimate_anthropic_input_tokens;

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
        // No argument → JS default `body = {}` → counts 0.
        let body = args.first().cloned().unwrap_or_else(|| serde_json::json!({}));
        replayed += 1;
        let got = estimate_anthropic_input_tokens(&body);
        if let Some(expected) = case.get("ok") {
            let want = expected.as_u64().unwrap_or_else(|| {
                panic!("unexpected ok shape: {case}")
            });
            match got {
                Ok(g) if g == want => {}
                other => mismatches.push(format!("{case}\n  got {other:?}, want {want}")),
            }
        } else {
            // Recorded JS throw — the null-body TypeError.
            if got.is_ok() {
                mismatches.push(format!("{case}\n  got Ok, want JS throw"));
            }
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 10, "only {replayed} cases replayed");
}
