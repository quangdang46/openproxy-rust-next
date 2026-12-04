//! Replay the rust-anything recorded corpus (`cases.jsonl`, 228 cases
//! generated against the JS original in `open-sse/services/cursorModels.js`)
//! through the typed API.
//!
//! - `resolveCursorModels` (103 cases) and `clearCursorModelCache` (1)
//!   are fetch/cache/http2 functions that stay JS-side — not part of the
//!   typed API; skipped.
//! - Cases with wire-marker objects (`$bytes`, `$utf16`, `$undefined`, …)
//!   are skipped and counted.
//! - Recorded errors must match the typed API's `Err` text.

use cursormodels_rs::{
    merge_cursor_model_flags, parse_cursor_available_models,
    parse_cursor_usable_models, resolve_auto_model_selection,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire-marker object
/// (single-key object whose key starts with `$`).
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

fn models_to_json(v: Vec<cursormodels_rs::CursorUsableModel>) -> Value {
    Value::Array(v.iter().map(|m| m.to_value()).collect())
}

fn avail_to_json(v: Vec<cursormodels_rs::CursorAvailableModel>) -> Value {
    Value::Array(v.iter().map(|m| m.to_value()).collect())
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
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        // JS-side functions and marker-carrying args are out of scope.
        if matches!(fname, "resolveCursorModels" | "clearCursorModelCache")
            || args.iter().any(has_marker)
        {
            skipped += 1;
            continue;
        }

        let a0 = args.first().cloned().unwrap_or(Value::Null);
        let a1 = args.get(1).cloned().unwrap_or(Value::Null);

        let actual: Result<Value, String> = match fname {
            "parseCursorUsableModels" => parse_cursor_usable_models(&a0).map(models_to_json),
            "parseCursorAvailableModels" => {
                parse_cursor_available_models(&a0).map(avail_to_json)
            }
            "mergeCursorModelFlags" => merge_cursor_model_flags(&a0, &a1),
            "resolveAutoModelSelection" => resolve_auto_model_selection(&a0)
                .map(|o| o.map(|s| s.to_value()).unwrap_or(Value::Null)),
            _ => {
                skipped += 1;
                continue;
            }
        };

        match (actual, case.get("error"), case.get("ok")) {
            (Err(e), Some(expected), _) => {
                let emsg = e.strip_prefix("TypeError: ").unwrap_or(&e);
                if expected.as_str() == Some(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname}: error mismatch: expected {expected}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname}: unexpected error {e} (recorded ok={:?})",
                case.get("ok")
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if has_marker(ok) {
                    skipped += 1;
                } else if &actual == ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname}: expected {}, got {actual}",
                        serde_json::to_string(ok).unwrap()
                    ));
                }
            }
            (Ok(_), None, None) => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only values)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 80, "only {ran} recorded cases replayed");
}
