//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! The typed `&str` API cannot express the JS truthy-non-string inputs that
//! raise `TypeError: message.toLowerCase is not a function` — those error
//! recordings are skipped. Falsy non-string inputs (`null`, `0`, `false`)
//! produce `false` in JS, which the typed API also produces for the
//! canonical string forms; only real string args are replayed.

use executors_browserExecutableCheck::{is_missing_browser_executable, is_missing_display};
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
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let message = args.first().cloned().unwrap_or(Value::Null);

        // Only real JS strings are representable in the `&str` API.
        let Some(text) = message.as_str().map(str::to_string) else {
            skipped += 1;
            continue;
        };

        let got = match fname {
            "isMissingBrowserExecutable" => is_missing_browser_executable(&text),
            "isMissingDisplay" => is_missing_display(&text),
            _ => {
                skipped += 1;
                continue;
            }
        };

        match case.get("ok").and_then(Value::as_bool) {
            Some(want) if case.get("error").is_none() => {
                ran += 1;
                if got != want {
                    mismatches.push(format!(
                        "{fname} args={args:?}: expected {want}, got {got}"
                    ));
                }
            }
            _ => {
                // Recorded `error` cases (non-string TypeErrors) or
                // non-boolean expectations — not representable.
                skipped += 1;
            }
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "mismatches:\n{}", mismatches.join("\n"));
    assert!(ran >= 1, "only {ran}/{total} recorded cases replayed");
}
