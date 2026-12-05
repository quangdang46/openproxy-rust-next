//! Replay the rust-anything recorded corpus (`cases.jsonl`, generated
//! against the JS original) through the typed API.
//!
//! `buildGeminiPrompt(messages)` / `buildGeminiToolPrompt(effectiveMessages)`
//! return `Result<String, _>`; the recorded `ok` is always a JSON
//! string. A `{"$utf16":…}` marker `ok` (lone surrogates — unrepresentable
//! in a Rust `String`) is skipped and counted. `port::` honors wire
//! markers in args verbatim. Error strings keep the port's JS-style
//! `<Name>Error: ` prefix; the recording stores the bare
//! `Error.message`.

use executors_gemini_web::{build_gemini_prompt, build_gemini_tool_prompt};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Strip a leading `<Name>Error: ` prefix.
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
        let fn_name = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let actual: Result<String, String> = match fn_name {
            "buildGeminiPrompt" if !args.is_empty() => build_gemini_prompt(&args[0]),
            "buildGeminiToolPrompt" if !args.is_empty() => {
                build_gemini_tool_prompt(&args[0])
            }
            other => {
                skipped += 1;
                eprintln!("unknown fn {other}");
                continue;
            }
        };
        ran += 1;
        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match &actual {
                Err(e) if js_error_message(e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v:?})"
                )),
            }
        } else {
            match (case.get("ok"), &actual) {
                (Some(Value::String(expected)), Ok(actual)) if actual == expected => {}
                // Non-string `ok` (e.g. $utf16 lone-surrogate marker) is
                // unrepresentable in the typed String API.
                (Some(ok), _) if !ok.is_string() => skipped += 1,
                (Some(expected), Ok(actual)) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {actual:?}"
                )),
                (Some(expected), Err(e)) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
                (None, _) => {}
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
    assert!(ran > 0, "no recorded cases replayed");
}
