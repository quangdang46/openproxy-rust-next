//! Replay the rust-anything recorded corpus (`cases.jsonl`, 178 cases
//! generated against the JS original) through the typed API.
//!
//! All recorded arguments are plain JSON (no wire markers in this
//! corpus), so every case is representable: `getOpenAIResponsesEventName`
//! compares `Option<Value>` (`None` ≡ JS `null`), and
//! `isOpenAIResponsesTerminalEvent` compares `bool`.

use responsesstreamhelpers_rs::{
    is_openai_responses_terminal_event, openai_responses_event_name,
};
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
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let (Some(event_name), Some(chunk)) = (args.first(), args.get(1)) else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };

        ran += 1;
        match f {
            "getOpenAIResponsesEventName" => {
                let actual = openai_responses_event_name(event_name, chunk);
                let expected = if expected.is_null() {
                    None
                } else {
                    Some(expected.clone())
                };
                if actual != expected {
                    mismatches.push(format!(
                        "args={args:?}: expected {expected:?}, got {actual:?}"
                    ));
                }
            }
            "isOpenAIResponsesTerminalEvent" => {
                let actual = is_openai_responses_terminal_event(event_name, chunk);
                let expected = expected.as_bool();
                match expected {
                    Some(e) if e == actual => {}
                    _ => mismatches.push(format!(
                        "args={args:?}: expected {expected:?}, got {actual}"
                    )),
                }
            }
            other => {
                skipped += 1;
                mismatches.push(format!("unknown fn {other:?}"));
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 150, "only {ran} recorded cases replayed");
}
