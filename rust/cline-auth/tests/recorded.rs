//! Replay the rust-anything recorded corpus (`cases.jsonl`, 24 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is string-only; the JS original maps every non-string
//! argument to `""`. That collapse is observably identical, so non-string
//! arguments are replayed as `""` — the recorded `""` outputs verify the
//! convention. All recorded outputs are strings, so nothing is skipped.

use clineauth_rs::{cline_access_token, cline_authorization_header};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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

        let Some(expected) = case.get("ok").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // String arg → itself; anything else → "" (JS non-string → "").
        let token = args
            .first()
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        ran += 1;
        let actual = match f {
            "getClineAccessToken" => cline_access_token(&token),
            "getClineAuthorizationHeader" => cline_authorization_header(&token),
            other => {
                skipped += 1;
                mismatches.push(format!("unknown fn {other:?}"));
                continue;
            }
        };
        if actual != expected {
            mismatches.push(format!(
                "fn={f} arg={:?}: expected {expected:?}, got {actual:?}",
                args.first()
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
    assert!(ran >= 20, "only {ran} recorded cases replayed");
}
