//! Replay the rust-anything recorded corpus (`cases.jsonl`, 2 130 cases
//! generated against the JS original) through the typed API.
//!
//! Cases that exercise JS-only coercions the typed domain cannot express —
//! string/BigInt/Date/`null` arguments, non-numeric `ok` results, thrown
//! `TypeError`s — are skipped and counted, not failed. Everything
//! representable must match the recorded output exactly.

use max_tokens::{MaxTokensInput, adjust_max_tokens};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"))
}

fn is_num_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$num"))
}

/// Decode a recorded JSON number, including the `{"$num": "…"}` markers the
/// wire uses for NaN / ±Infinity / -0. Returns `None` for non-numeric values.
fn js_num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        _ if is_num_marker(v) => {
            let s = v.get("$num")?.as_str()?;
            Some(match s {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                "-0" => -0.0,
                _ => s.parse::<f64>().ok()?,
            })
        }
        _ => None,
    }
}

/// A field that is absent, `null` or `{"$undefined":true}` maps to `None`
/// (all JS-falsy for our purposes); a number maps to `Some`; anything else
/// is unrepresentable → `Err`.
fn opt_num(v: Option<&Value>) -> Result<Option<f64>, ()> {
    match v {
        None => Ok(None),
        Some(v) if v.is_null() || is_undef_marker(v) => Ok(None),
        Some(v) => js_num(v).map(Some).ok_or(()),
    }
}

/// Returns `Ok(input)` when the recorded `(body, ceiling)` pair is fully
/// representable in the typed domain, `Err(())` otherwise.
fn decode(args: &[Value]) -> Result<(MaxTokensInput, Option<f64>), ()> {
    // Missing body / null body → JS throws TypeError; unrepresentable.
    let body = args.first().ok_or(())?;
    if body.is_null() {
        return Err(());
    }

    let max_tokens = opt_num(body.get("max_tokens"))?;
    let has_tools = body
        .get("tools")
        .and_then(Value::as_array)
        .is_some_and(|t| !t.is_empty());
    let thinking_budget_tokens = match body.get("thinking") {
        Some(Value::Object(_)) => opt_num(body.pointer("/thinking/budget_tokens"))?,
        _ => None, // `thinking?.budget_tokens` → undefined for non-objects
    };

    // `ceiling = DEFAULT` default parameter applies only for `undefined`
    // (absent or {"$undefined":true}); `null` changes JS semantics
    // (`> null` → `> 0`, may return null) → unrepresentable.
    let ceiling = match args.get(1) {
        None => None,
        Some(v) if is_undef_marker(v) => None,
        Some(v) if v.is_null() => return Err(()),
        Some(v) => Some(js_num(v).ok_or(())?),
    };

    Ok((
        MaxTokensInput {
            max_tokens,
            has_tools,
            thinking_budget_tokens,
        },
        ceiling,
    ))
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

        // Thrown cases and non-numeric results can't be expressed by the
        // typed API.
        let expected = match case.get("ok").and_then(js_num) {
            Some(n) if !n.is_nan() => n,
            _ => {
                skipped += 1;
                continue;
            }
        };
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let (input, ceiling) = match decode(&args) {
            Ok(v) => v,
            Err(()) => {
                skipped += 1;
                continue;
            }
        };

        ran += 1;
        let actual = adjust_max_tokens(&input, ceiling);
        // f64 `==` treats -0 == 0 (matching JS `===` for our purposes here);
        // NaN never reaches this point.
        if actual != expected {
            mismatches.push(format!(
                "args={:?} ceiling={ceiling:?}: expected {expected}, got {actual}",
                case.get("args")
            ));
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only coercions)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 500, "only {ran} recorded cases replayed");
}
