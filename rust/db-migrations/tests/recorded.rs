//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1 case generated
//! against the JS original) through the typed API.
//!
//! `latestVersion` takes no arguments and returns a number, so every
//! recorded case is representable; nothing is skipped.

use migrations_rs::latest_version;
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

        let expected = match case.get("ok").and_then(Value::as_u64) {
            Some(n) => n as u32,
            _ => {
                skipped += 1;
                continue;
            }
        };
        // `latestVersion()` is nullary; any recorded args are ignored (the
        // corpus has none).
        if !case
            .get("args")
            .and_then(Value::as_array)
            .is_none_or(|a| a.is_empty())
        {
            skipped += 1;
            continue;
        }

        ran += 1;
        let actual = latest_version();
        if actual != expected {
            mismatches.push(format!("expected {expected}, got {actual}"));
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 1, "only {ran} recorded cases replayed");
}
