//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `hasSpecializedExecutor` replays for real string arguments. JS
//! `ToPropertyKey` coercion of non-string inputs (numbers, booleans,
//! `null`, objects, arrays) is a documented divergence — skipped.
//! `getExecutor` recordings are `js_only` (class instances cannot cross
//! any bridge) — skipped.

use executors_index::has_specialized_executor;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        if fname != "hasSpecializedExecutor" {
            skipped += 1;
            continue;
        }
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(provider) = args.first().and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let Some(want) = case.get("ok").and_then(Value::as_bool) else {
            skipped += 1;
            continue;
        };
        if case.get("error").is_some() {
            skipped += 1;
            continue;
        }

        ran += 1;
        let got = has_specialized_executor(provider);
        if got != want {
            mismatches.push(format!(
                "hasSpecializedExecutor({provider:?}): expected {want}, got {got}"
            ));
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 15, "only {ran}/{total} recorded cases replayed");
}
