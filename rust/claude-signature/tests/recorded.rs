//! Replay the rust-anything recorded corpus (`cases.jsonl`, 24 cases
//! generated against the JS original) through the typed API.
//!
//! The JS original maps falsy arguments to `""` (`rawSignature || ""`)
//! and throws `TypeError` on truthy non-strings — the typed API takes
//! `&str`, so falsy non-strings replay as `""` (observably identical:
//! both functions return `false`) and truthy non-strings are skipped.
//! All recorded `ok` values are booleans.

use claudesignature_rs::{has_claude_signature_prefix, is_valid_claude_signature};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// JS `(rawSignature || "")` for plain JSON: falsy → `""`, string →
/// itself, anything else → `None` (JS would throw TypeError).
fn js_arg(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some(String::new()),
        Value::Bool(b) if !*b => Some(String::new()),
        Value::Number(n) if n.as_f64().is_some_and(|f| f == 0.0) => {
            Some(String::new())
        }
        Value::String(s) if s.is_empty() => Some(String::new()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    }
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
        let (Some(raw), Some(expected)) = (args.first(), case.get("ok")) else {
            skipped += 1;
            continue;
        };
        let Some(expected) = expected.as_bool() else {
            skipped += 1;
            continue;
        };
        let Some(arg) = js_arg(raw) else {
            skipped += 1;
            continue;
        };

        ran += 1;
        let actual = match f {
            "hasClaudeSignaturePrefix" => has_claude_signature_prefix(&arg),
            "isValidClaudeSignature" => is_valid_claude_signature(&arg),
            other => {
                skipped += 1;
                mismatches.push(format!("unknown fn {other:?}"));
                continue;
            }
        };
        if actual != expected {
            mismatches.push(format!(
                "fn={f} arg={raw:?}: expected {expected}, got {actual}"
            ));
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // The corpus's only `ok` cases are falsy args and "x" (6 total);
    // every other recording is a JS TypeError on truthy non-strings.
    assert!(ran >= 6, "only {ran} recorded cases replayed");
}
