//! Replay the rust-anything recorded corpus (`cases.jsonl`, 273 cases
//! generated against the JS original — 27 recorded JS throws) through
//! the typed API.
//!
//! `openaiToVertexRequest` takes five arbitrary JSON values
//! (`model`, `body`, `stream`, `credentials`, `entropy`) — `port::` is
//! the JS-semantics engine and honors wire markers, so args pass
//! through verbatim with full fidelity. A case with `ok` must produce
//! an equal `Value`; a case with `error` must produce `Err` carrying
//! the recorded message.

use openai_to_vertex::openai_to_vertex_request;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Strip a leading `<Name>Error: ` prefix — the port emits
/// `"TypeError: Cannot read …"` while the recording stores the JS
/// `Error.message` (`"Cannot read …"`).
fn js_error_message(e: &str) -> &str {
    if let Some((head, tail)) = e.split_once(": ")
        && head.ends_with("Error")
    {
        return tail;
    }
    e
}

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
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
        if args.len() < 5 {
            mismatches.push(format!("case has {} args, expected 5", args.len()));
            continue;
        }
        ran += 1;
        let actual = openai_to_vertex_request(&args[0], &args[1], &args[2], &args[3], &args[4]);
        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match actual {
                // The port prefixes JS-style errors (`TypeError: …`);
                // the recording stores the bare `Error.message`.
                Err(e) if js_error_message(&e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match actual {
                Ok(v) if v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "args={args:?}: expected {expected}, got Err({e})"
                )),
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 250, "only {ran} recorded cases replayed");
}
