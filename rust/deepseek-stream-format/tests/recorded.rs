//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1387 cases
//! generated against the JS original) through the typed API.
//!
//! Typed domain: `&str` for the string receivers and `&[Value]` for the
//! citation list. `$undefined`/`$num` markers are honored; `$buffer`/
//! `$bytes` are honored inside citation-field coercion. Cases needing
//! `$utf16` (lone surrogates), `$bigint`, or non-string/non-array
//! receivers (JS `TypeError`s, objects with `.length`/`.filter`) are
//! unrepresentable and skipped.

use deepseek_stream_format_rs::{
    append_search_citations, clean_deep_seek_token, format_stream_content, is_search_model,
    is_thinking_model,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` (or a nested value) uses a wire marker the typed API
/// cannot represent. `$undefined`/`$num`/`$buffer`/`$bytes` are handled.
fn has_foreign_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            let foreign = o
                .keys()
                .any(|k| matches!(k.as_str(), "$utf16" | "$bigint" | "$utf16obj"));
            foreign || o.values().any(has_foreign_marker)
        }
        Value::Array(a) => a.iter().any(has_foreign_marker),
        _ => false,
    }
}

fn as_str_arg(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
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
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if args.iter().any(has_foreign_marker)
            || case.get("ok").is_some_and(has_foreign_marker)
        {
            skipped += 1;
            continue;
        }
        let expected_err = case.get("error").and_then(Value::as_str);

        match f {
            "isThinkingModel" | "isSearchModel" | "cleanDeepSeekToken" => {
                let Some(arg) = as_str_arg(args.first()) else {
                    skipped += 1;
                    continue;
                };
                if expected_err.is_some() {
                    skipped += 1;
                    continue;
                }
                let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                ran += 1;
                let actual = match f {
                    "isThinkingModel" => Value::Bool(is_thinking_model(arg)),
                    "isSearchModel" => Value::Bool(is_search_model(arg)),
                    _ => Value::String(clean_deep_seek_token(arg)),
                };
                if actual != expected {
                    mismatches.push(format!("{f}({arg:?}): expected {expected}, got {actual}"));
                }
            }
            "formatStreamContent" => {
                let (Some(raw), Some(model)) =
                    (as_str_arg(args.first()), as_str_arg(args.get(1)))
                else {
                    skipped += 1;
                    continue;
                };
                if expected_err.is_some() {
                    skipped += 1;
                    continue;
                }
                let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                ran += 1;
                let actual = format_stream_content(raw, model);
                if actual != expected.as_str().unwrap_or("") {
                    mismatches.push(format!(
                        "formatStreamContent({raw:?}, {model:?}): expected {expected}, got {actual:?}"
                    ));
                }
            }
            "appendSearchCitations" => {
                let (Some(items), Some(model)) = (
                    args.first().and_then(Value::as_array),
                    as_str_arg(args.get(1)),
                ) else {
                    skipped += 1;
                    continue;
                };
                ran += 1;
                match (append_search_citations(items, model), expected_err) {
                    (Ok(actual), None) => {
                        let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                        if actual != expected.as_str().unwrap_or("") {
                            mismatches.push(format!(
                                "appendSearchCitations({items:?}, {model:?}): expected {expected}, got {actual:?}"
                            ));
                        }
                    }
                    (Err(e), Some(err)) if e == err => {}
                    (Ok(actual), Some(err)) => mismatches.push(format!(
                        "appendSearchCitations({items:?}, {model:?}): expected error {err}, got ok {actual:?}"
                    )),
                    (Err(e), None) => mismatches.push(format!(
                        "appendSearchCitations({items:?}, {model:?}): expected ok, got error {e}"
                    )),
                    (Err(e), Some(err)) => mismatches.push(format!(
                        "appendSearchCitations({items:?}, {model:?}): expected error {err}, got {e}"
                    )),
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("recorded: {ran}/{total} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(20)].join("\n")
    );
}
