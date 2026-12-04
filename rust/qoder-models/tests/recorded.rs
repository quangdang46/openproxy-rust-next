//! Replay the rust-anything recorded corpus (`cases.jsonl`, 88 cases
//! generated against the JS original in `open-sse/services/qoderModels.js`)
//! through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`, `$aliasproto`) — or out-of-domain
//! argument shapes (non-string `isQoderPat` args, non-array `models`,
//! non-Map/Array `rawConfigs`) are skipped and counted, not failed.
//! Everything representable must match the recorded output exactly.

use qodermodels_rs::{QoderCatalog, RawConfigs, is_qoder_pat, routable_qoder_models};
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

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Build the typed `QoderCatalog` from a recorded plain-JSON catalog
/// argument. Returns `Err(())` for out-of-domain shapes.
fn to_catalog(arg: &Value) -> Result<Option<QoderCatalog<'_>>, ()> {
    if !js_truthy(arg) {
        return Ok(None);
    }
    // Truthy non-object catalog: no `models`/`rawConfigs` members in JS.
    let Value::Object(cat) = arg else {
        return Ok(Some(QoderCatalog::default()));
    };
    let models = match cat.get("models") {
        None => None,
        Some(m) if !js_truthy(m) => None,
        Some(Value::Array(a)) => Some(a.as_slice()),
        Some(_) => return Err(()), // truthy non-array → JS TypeError
    };
    let raw_configs = match cat.get("rawConfigs") {
        None => None,
        Some(rc) if !js_truthy(rc) => None,
        Some(Value::Object(_)) => {
            // A *plain* JSON object is a JS plain object — `.keys()` is
            // not a function and the original throws. The typed API's
            // `RawConfigs::Map` models a JS `Map`, which the wire
            // carries as a `$map` marker (already skipped above).
            // Recorded plain-object cases exercise the documented
            // divergence — skip them.
            return Err(());
        }
        Some(Value::Array(a)) => Some(RawConfigs::Entries(a.as_slice())),
        Some(_) => return Err(()),
    };
    Ok(Some(QoderCatalog {
        models,
        raw_configs,
    }))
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
            "isQoderPat" => match arg0.as_str() {
                Some(s) => Ok(Value::Bool(is_qoder_pat(s))),
                None => {
                    skipped += 1;
                    continue;
                }
            },
            "routableQoderModels" => match to_catalog(&arg0) {
                Ok(cat) => routable_qoder_models(cat.as_ref())
                    .map(|v| Value::Array(v.iter().map(|m| m.to_value()).collect())),
                Err(()) => {
                    skipped += 1;
                    continue;
                }
            },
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
    assert!(ran >= 10, "only {ran} recorded cases replayed");
}
