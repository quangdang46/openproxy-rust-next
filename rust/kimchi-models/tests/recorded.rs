//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1749 cases
//! generated against the JS original in `open-sse/services/kimchiModels.js`)
//! through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`, `$aliasproto`, `$buffer`) — are
//! skipped and counted, not failed. Everything representable must
//! match the recorded output exactly.

use kimchimodels_rs::{build_kimchi_models_url, normalize_kimchi_model};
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

        let actual: Value = match fname {
            // Non-string endpoint → JS `""` → default; all non-string JSON
            // values model as `None` in the typed signature.
            "buildKimchiModelsUrl" => {
                Value::String(build_kimchi_models_url(arg0.as_str()))
            }
            "normalizeKimchiModel" => match normalize_kimchi_model(&arg0) {
                Some(v) => v,
                None => Value::Null,
            },
            _ => {
                skipped += 1;
                continue;
            }
        };

        match (case.get("error"), case.get("ok")) {
            (Some(expected), _) => {
                mismatches.push(format!(
                    "{fname} args={arg0:?}: recorded error {expected} but typed API returned ok"
                ));
            }
            (None, Some(ok)) => {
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
            (None, None) => skipped += 1,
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
    assert!(ran >= 500, "only {ran} recorded cases replayed");
}
