//! Replay the rust-anything recorded corpus (`cases.jsonl`, 220 cases
//! generated against the JS original) through the typed API.
//!
//! `translateSessionId(sessionId, clientTool)` — `args[0]` is an
//! arbitrary JS value passed verbatim as `&Value` (the port honors
//! wire markers exactly); `args[1]` is a string or `{"$undefined":true}`
//! → `Option<&str>` (`None` ≡ JS `undefined` → `"generic"`). `ok` is
//! always the `ses_…` string.

use executors_opencode_zen::translate_session_id;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undefined(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
    })
}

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
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(session_id) = args.first() else {
            skipped += 1;
            continue;
        };
        let client_tool = match args.get(1) {
            None => None,
            Some(v) if is_undefined(v) => None,
            Some(Value::String(s)) => Some(s.as_str()),
            // Non-string clientTool is unrepresentable in `Option<&str>`.
            Some(_) => {
                skipped += 1;
                continue;
            }
        };
        let Some(expected) = case.get("ok").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };

        ran += 1;
        match translate_session_id(session_id, client_tool) {
            Ok(actual) if actual == expected => {}
            Ok(actual) => mismatches.push(format!(
                "args={args:?}: expected {expected:?}, got {actual:?}"
            )),
            Err(e) => mismatches.push(format!(
                "args={args:?}: expected {expected:?}, got Err({e})"
            )),
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 200, "only {ran} recorded cases replayed");
}
