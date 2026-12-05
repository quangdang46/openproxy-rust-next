//! Replay the rust-anything recorded corpus (`cases.jsonl`, 7818 cases
//! generated against the JS original in `open-sse/services/combo.js`)
//! through the typed API.
//!
//! Unlike sibling crates, marker objects are NOT skipped: the typed API
//! is built on the same JS-semantics engine (`src/port.rs` via
//! `js-bridge`), so `{"$undefined":…}`/`{"$utf16":…}`/`{"$num":…}` args
//! replay exactly. The only normalization is on the RESULT side:
//! `detectRequiredCapabilities`' `{"$set":[…]}` unwraps to `Vec<String>`,
//! `isZeroContentResponse` to `bool`, and `getComboModelsFromData`'s
//! `null` to `None`.
//!
//! Recorded errors must match the typed API's `Err` text (bare V8
//! message, `TypeError: ` prefix tolerated on either side).

use combo_utils_rs::{
    detect_required_capabilities, get_combo_models_from_data, is_zero_content_response,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn strip_err_prefix(e: &str) -> &str {
    for p in ["TypeError: ", "RangeError: ", "URIError: "] {
        if let Some(r) = e.strip_prefix(p) {
            return r;
        }
    }
    e
}

/// `{"$set": [..]}` → `Vec<String>`; `None` if the shape is unexpected.
fn expected_set(ok: &Value) -> Option<Vec<String>> {
    ok.get("$set")?
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect()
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
        let a0 = args.first().cloned().unwrap_or(Value::Null);
        let a1 = args.get(1).cloned().unwrap_or(Value::Null);

        // Normalize the typed result into the recorded `ok`/`error` shape.
        let actual: Result<Value, String> = match fname {
            "detectRequiredCapabilities" => match detect_required_capabilities(&a0) {
                Ok(caps) => Ok(Value::Array(
                    caps.into_iter().map(Value::String).collect(),
                )),
                Err(e) => Err(e),
            },
            "isZeroContentResponse" => is_zero_content_response(&a0).map(Value::Bool),
            "getComboModelsFromData" => {
                get_combo_models_from_data(&a0, &a1).map(|o| o.unwrap_or(Value::Null))
            }
            _ => {
                skipped += 1;
                continue;
            }
        };

        let ok = case.get("ok");
        // For detectRequiredCapabilities the recorded ok is `{"$set":[..]}`;
        // unwrap it to the plain array for comparison.
        let expected_ok: Option<Value> = if fname == "detectRequiredCapabilities" {
            ok.and_then(|o| {
                expected_set(o).map(|caps| {
                    Value::Array(caps.into_iter().map(Value::String).collect())
                })
            })
        } else {
            ok.cloned()
        };
        let expected_ok_present = ok.is_some() && (fname != "detectRequiredCapabilities" || expected_ok.is_some());

        match (actual, case.get("error"), expected_ok_present) {
            (Err(e), Some(expected), _) => {
                let emsg = expected.as_str().unwrap_or("");
                if strip_err_prefix(&e) == strip_err_prefix(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname}: error mismatch: expected {emsg}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname}: unexpected error {e} (recorded ok={ok:?})"
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, true) => {
                if Some(&actual) == expected_ok.as_ref() {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname}: expected {}, got {actual}",
                        serde_json::to_string(&expected_ok).unwrap()
                    ));
                }
            }
            (Ok(_), None, false) => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // 7818 recorded cases; allow a small skip margin for shapes the
    // typed surface cannot express.
    assert!(ran >= 7000, "only {ran} recorded cases replayed");
}
