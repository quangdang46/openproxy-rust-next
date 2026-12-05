//! Replay the rust-anything recorded corpus (`cases.jsonl`
//! generated against the JS original) through the typed API.
//!
//! `port::` is the JS-semantics engine and honors wire markers
//! (`$undefined`, `$num`, `$utf16`, `$bytes`, …) exactly like the
//! recorded original, so args pass through the `&Value` boundary
//! verbatim. Missing trailing args are padded with the JS `undefined`
//! marker (`js::undefined()`). A case with `ok` must produce an equal
//! result; a case with `error` must produce `Err` carrying the
//! recorded message (the port prefixes JS-style errors —
//! `TypeError: …` — while the recording stores the bare
//! `Error.message`).

use openai_to_gemini_request::{openai_to_gemini_request, openai_to_gemini_c_l_i_request, openai_to_antigravity_request};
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
        match fn_name {
            "openaiToGeminiRequest" => {
                let a: Vec<Value> = (0..5)
                    .map(|i| args.get(i).cloned().unwrap_or_else(openai_to_gemini_request::js::undefined))
                    .collect();
                let actual = openai_to_gemini_request(&a[0], &a[1], &a[2], &a[3], &a[4]);
                
        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match actual {
                Err(e) if js_error_message(&e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match actual {
                Ok(v) if v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
            }
        }
        ran += 1;
            }
            "openaiToGeminiCLIRequest" => {
                let a: Vec<Value> = (0..5)
                    .map(|i| args.get(i).cloned().unwrap_or_else(openai_to_gemini_request::js::undefined))
                    .collect();
                let actual = openai_to_gemini_c_l_i_request(&a[0], &a[1], &a[2], &a[3], &a[4]);
                
        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match actual {
                Err(e) if js_error_message(&e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match actual {
                Ok(v) if v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
            }
        }
        ran += 1;
            }
            "openaiToAntigravityRequest" => {
                let a: Vec<Value> = (0..5)
                    .map(|i| args.get(i).cloned().unwrap_or_else(openai_to_gemini_request::js::undefined))
                    .collect();
                let actual = openai_to_antigravity_request(&a[0], &a[1], &a[2], &a[3], &a[4]);
                
        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match actual {
                Err(e) if js_error_message(&e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match actual {
                Ok(v) if v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
            }
        }
        ran += 1;
            }
            other => {
                skipped += 1;
                eprintln!("unknown fn {other}");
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
