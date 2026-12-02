//! Replay the rust-anything recorded corpus (`cases.jsonl`, 502 cases
//! generated against the JS original) through the typed API.
//!
//! `{"$undefined":true}` and `{"$num":"…"}` markers are honored by the
//! typed API (JS `undefined` / the encoded JS number). Any other
//! single-key `$…` wire marker is unrepresentable in a plain
//! `serde_json::Value` and the case is skipped — the corpus contains
//! none.

use minimax_code_usage_rs::{Membership, PlanWindow, parse_membership, parse_plan_windows};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` (or a nested value) is a single-key wire-marker object
/// the typed API cannot represent (`$undefined`/`$num` are handled).
fn has_foreign_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            let foreign = o
                .keys()
                .any(|k| k.starts_with('$') && k != "$undefined" && k != "$num");
            foreign || o.values().any(has_foreign_marker)
        }
        Value::Array(a) => a.iter().any(has_foreign_marker),
        _ => false,
    }
}

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64)
}

/// Compare a [`Membership`] against the recorded JS object field-wise
/// (JSON `50` vs `50.0` number representations differ as `Value`s).
fn membership_matches(m: &Membership, expected: &Value) -> bool {
    let get = |k: &str| expected.get(k);
    m.has_token_plan == get("hasTokenPlan").and_then(Value::as_bool)
        && m.op_group_id.as_deref() == get("opGroupId").and_then(Value::as_str)
        && m.tier.as_deref() == get("tier").and_then(Value::as_str)
        && num(get("expiresAt")) == m.expires_at
        && m.balance.as_deref() == get("balance").and_then(Value::as_str)
}

fn window_matches(w: &PlanWindow, expected: &Value) -> bool {
    num(expected.get("used")) == Some(w.used)
        && num(expected.get("total")) == Some(w.total)
        && num(expected.get("remaining")) == Some(w.remaining)
        && num(expected.get("remainingPercentage")) == Some(w.remaining_percentage)
        && w.name == expected.get("name").and_then(Value::as_str).unwrap_or("")
        && match (w.reset_at.as_deref(), expected.get("resetAt")) {
            (Some(a), Some(Value::String(b))) => a == b,
            (None, Some(Value::Null)) | (None, None) => true,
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
        if args.iter().any(has_foreign_marker) {
            skipped += 1;
            continue;
        }
        // A missing arg is JS `undefined`; `null` exercises the same
        // optional-chaining paths for both parsers.
        let arg = args.first().cloned().unwrap_or(Value::Null);

        match f {
            "parseMembership" => {
                if case.get("error").is_some() {
                    skipped += 1;
                    continue;
                }
                let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                ran += 1;
                let actual = parse_membership(&arg);
                if !membership_matches(&actual, &expected) {
                    mismatches.push(format!(
                        "parseMembership {arg}: expected {expected}, got {}",
                        actual.to_value()
                    ));
                }
            }
            "parsePlanWindows" => {
                match (case.get("ok"), case.get("error")) {
                    (Some(ok), None) => {
                        let expected = ok.as_array().cloned().unwrap_or_default();
                        ran += 1;
                        match parse_plan_windows(&arg) {
                            Ok(actual) => {
                                let good = actual.len() == expected.len()
                                    && actual
                                        .iter()
                                        .zip(expected.iter())
                                        .all(|(w, e)| window_matches(w, e));
                                if !good {
                                    mismatches.push(format!(
                                        "parsePlanWindows {arg}: expected {expected:?}, got {:?}",
                                        actual.iter().map(PlanWindow::to_value).collect::<Vec<_>>()
                                    ));
                                }
                            }
                            Err(e) => mismatches.push(format!(
                                "parsePlanWindows {arg}: expected ok, got error {e}"
                            )),
                        }
                    }
                    (None, Some(err)) => {
                        ran += 1;
                        match parse_plan_windows(&arg) {
                            Err(e) if e == err.as_str().unwrap_or("") => {}
                            other => mismatches.push(format!(
                                "parsePlanWindows {arg}: expected error {err}, got {other:?}"
                            )),
                        }
                    }
                    _ => skipped += 1,
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 480, "only {ran} recorded cases replayed");
}
