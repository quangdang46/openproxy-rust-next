//! Replay the rust-anything recorded corpus (`cases.jsonl`, 113 cases
//! generated against the JS original) through the typed API.
//!
//! All three exports take/return plain JSON values; cases containing
//! wire-marker objects (`{"$undefined":…}`, `{"$utf16":…}`, `{"$num":…}`,
//! …) exercise JS-semantics the plain-`Value` domain cannot express —
//! they are skipped and counted. `asRecord` maps JS `null` ↔ `None`;
//! the `hasMalformed*` fns compare the boolean `ok` field.

use deepseek_web_tool_binding::{
    as_record, has_malformed_deep_seek_tool_intent, has_malformed_deep_seek_tool_markup,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$'))
    })
}

fn arg<'a>(args: &'a [Value], i: usize) -> Option<&'a Value> {
    args.get(i)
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
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if args.iter().any(is_marker) {
            skipped += 1;
            continue;
        }
        let expected = case.get("ok").cloned().unwrap_or(Value::Null);

        match fname {
            "asRecord" => {
                let Some(v) = arg(&args, 0) else {
                    skipped += 1;
                    continue;
                };
                ran += 1;
                let actual = as_record(v);
                let ok = if expected.is_null() {
                    actual.is_none()
                } else {
                    actual == Some(v)
                };
                if !ok {
                    mismatches.push(format!(
                        "asRecord({v}): expected {expected}, got {actual:?}"
                    ));
                }
            }
            "hasMalformedDeepSeekToolMarkup" => {
                let Some(v) = arg(&args, 0) else {
                    skipped += 1;
                    continue;
                };
                ran += 1;
                match has_malformed_deep_seek_tool_markup(v) {
                    Ok(b) => {
                        if Value::Bool(b) != expected {
                            mismatches.push(format!(
                                "hasMalformedDeepSeekToolMarkup({v}): expected {expected}, got {b}"
                            ));
                        }
                    }
                    Err(e) => mismatches.push(format!(
                        "hasMalformedDeepSeekToolMarkup({v}): Err({e})"
                    )),
                }
            }
            "hasMalformedDeepSeekToolIntent" => {
                let (Some(t), Some(rt)) = (arg(&args, 0), arg(&args, 1)) else {
                    skipped += 1;
                    continue;
                };
                ran += 1;
                match has_malformed_deep_seek_tool_intent(t, rt) {
                    Ok(b) => {
                        if Value::Bool(b) != expected {
                            mismatches.push(format!(
                                "hasMalformedDeepSeekToolIntent({t}, {rt}): expected {expected}, got {b}"
                            ));
                        }
                    }
                    Err(e) => mismatches.push(format!(
                        "hasMalformedDeepSeekToolIntent({t}, {rt}): Err({e})"
                    )),
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (wire-marker JS semantics)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 100, "only {ran} recorded cases replayed");
}
