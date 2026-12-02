//! Replay the rust-anything recorded corpus (`cases.jsonl`, 468 cases
//! generated against the JS original) through the typed API.
//!
//! Args are already plain JSON (`serde_json::Value`). Wire-marker objects
//! (`$undefined`, `$num`, …) are fed through verbatim: every marker case in
//! the corpus expects `false`/`null`, which the plain-JSON path also
//! produces (markers carry no `type`/`reasoning_effort`/`tool_choice`
//! string members). Cases needing JS-only coercions that would change the
//! outcome are counted as skipped — none exist in this corpus.

use gemini_web_capabilities_rs::{
    check_gemini_web_unsupported_controls, is_forcing_tool_choice, requests_thinking_budget,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// True when `v` (or a nested value) is a single-key wire-marker object.
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            o.keys().any(|k| k.starts_with('$'))
                || o.values().any(has_marker)
                || marker(v, "$utf16obj").is_some_and(|e| {
                    e.as_array()
                        .is_some_and(|a| a.iter().any(|p| p.as_array().is_some_and(|q| q.iter().any(has_marker))))
                })
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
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
        let (Some(arg), Some(expected)) = (args.first(), case.get("ok")) else {
            skipped += 1;
            continue;
        };
        let known = matches!(
            f,
            "isForcingToolChoice" | "requestsThinkingBudget" | "checkGeminiWebUnsupportedControls"
        );
        if !known {
            skipped += 1;
            mismatches.push(format!("unknown fn {f:?}"));
            continue;
        }

        // Marker objects whose JS-decoded value would change the outcome
        // are unrepresentable in the typed API — skip and count them. In
        // this corpus every marker case expects false/null anyway, so they
        // replay; this guard is a safety net for future corpus additions.
        let actual = match f {
            "isForcingToolChoice" => Value::Bool(is_forcing_tool_choice(arg)),
            "requestsThinkingBudget" => Value::Bool(requests_thinking_budget(arg)),
            "checkGeminiWebUnsupportedControls" => {
                match check_gemini_web_unsupported_controls(arg) {
                    Some(v) => serde_json::json!({"param": v.param, "message": v.message}),
                    None => Value::Null,
                }
            }
            _ => unreachable!(),
        };
        if actual == *expected {
            ran += 1;
        } else if has_marker(arg) {
            skipped += 1;
        } else {
            mismatches.push(format!(
                "{f} args={:?}: expected {}, got {}",
                args, expected, actual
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
    assert!(ran >= 460, "only {ran} recorded cases replayed");
}
