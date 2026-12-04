//! Replay the rust-anything recorded corpus (`cases.jsonl`, generated
//! against the JS original) through the typed API.
//!
//! `sessionKey`/`formatToolsHint` return `Result<String, _>` (a
//! non-string `ok` — e.g. a `$utf16` lone-surrogate marker — is
//! skipped); `parseOpenAIMessages`/`buildQuery` return
//! `Result<Value, _>`. `port::` honors wire markers in args verbatim.
//! Error strings keep the port's JS-style `<Name>Error: ` prefix; the
//! recording stores the bare `Error.message`.

use executors_perplexity_web::{
    build_query, format_tools_hint, parse_open_ai_messages, session_key,
};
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

        // String-returning fns: skip cases whose `ok` is not a plain
        // string (wire markers for lone surrogates etc.).
        let is_string_fn = matches!(fn_name, "sessionKey" | "formatToolsHint");
        if is_string_fn
            && case.get("error").is_none()
            && !case.get("ok").is_some_and(Value::is_string)
        {
            skipped += 1;
            continue;
        }

        let actual: Result<Value, String> = match fn_name {
            "sessionKey" if !args.is_empty() => session_key(&args[0]).map(Value::String),
            "formatToolsHint" if !args.is_empty() => {
                format_tools_hint(&args[0]).map(Value::String)
            }
            "parseOpenAIMessages" if !args.is_empty() => {
                parse_open_ai_messages(&args[0])
            }
            "buildQuery" if args.len() >= 3 => {
                build_query(&args[0], &args[1], &args[2])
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
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match &actual {
                Ok(v) if *v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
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
