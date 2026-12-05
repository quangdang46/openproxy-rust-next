//! Replay the rust-anything recorded corpus (`cases.jsonl`, 281 cases
//! generated against the JS original in `open-sse/services/nous.js`)
//! through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`, `$aliasproto`, `$buffer`) — are
//! skipped and counted, not failed. Everything representable must
//! match the recorded output exactly.

use nous_rs::{
    create_nous_api_key_probe, get_nous_api_key_validation_error,
    is_nous_api_key_accepted, normalize_nous_free_models, normalize_nous_models,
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
        let arg0 = args.first().cloned().unwrap_or(Value::Null);

        if has_marker(&arg0) {
            skipped += 1;
            continue;
        }

        let actual: Result<Value, String> = match fname {
            "normalizeNousModels" => Ok(Value::Array(
                normalize_nous_models(&arg0)
                    .iter()
                    .map(|m| m.to_value())
                    .collect(),
            )),
            "normalizeNousFreeModels" => Ok(Value::Array(
                normalize_nous_free_models(&arg0)
                    .iter()
                    .map(|m| m.to_value())
                    .collect(),
            )),
            "createNousApiKeyProbe" => Ok(create_nous_api_key_probe(&arg0).to_value()),
            "isNousApiKeyAccepted" => Ok(Value::Bool(is_nous_api_key_accepted(&arg0))),
            "getNousApiKeyValidationError" => {
                Ok(Value::String(get_nous_api_key_validation_error(&arg0)))
            }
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
                        "{fname} args={arg0:?}: error mismatch: expected {expected}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname} args={arg0:?}: unexpected error {e} (recorded ok={:?})",
                case.get("ok")
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname} args={arg0:?}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if has_marker(ok) {
                    skipped += 1;
                } else if &actual == ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={arg0:?}: expected {}, got {actual}",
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
    assert!(ran >= 100, "only {ran} recorded cases replayed");
}
