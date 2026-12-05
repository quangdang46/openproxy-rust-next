//! Replay the rust-anything recorded corpus (`cases.jsonl`, 211 cases
//! generated against the JS original) through the typed API.
//!
//! Unlike the thin typed ports (e.g. `executors-cursor`), this crate's
//! `port::` engine IS the JS-semantics layer: it interprets the
//! recorder's single-key wire markers (`{"$undefined":…}`, `{"$num":…}`,
//! `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`, `{"$set":…}`,
//! `{"$bigint":…}`, `{"$date":…}`, `{"$buffer":…}`) itself, so every
//! recorded case — including marker-bearing args — replays verbatim.
//!
//! Error cases: the recording stores `error` (the JS `Error#message`)
//! and `error_type` separately; the port's `Err(String)` embeds the
//! same message, sometimes prefixed with the error type
//! (`"TypeError: …"`). We assert the recorded message is contained in
//! the returned error rather than requiring byte equality.

use antigravity_to_openai_request::antigravity_to_openai_request;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ok_cases = 0usize;
    let mut err_cases = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        assert_eq!(args.len(), 3, "case args must be [model, body, stream]");

        let actual =
            antigravity_to_openai_request(args[0].clone(), args[1].clone(), args[2].clone());

        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            err_cases += 1;
            match actual {
                Err(e) if e.contains(expected_err) => {}
                Err(e) => mismatches.push(format!(
                    "args={args:?}: expected error containing {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            ok_cases += 1;
            match (actual, case.get("ok")) {
                (Ok(actual), Some(expected)) if actual == *expected => {}
                (Ok(actual), _) => mismatches.push(format!(
                    "args={args:?}: expected {:?}, got {actual}",
                    case.get("ok")
                )),
                (Err(e), _) => mismatches.push(format!(
                    "args={args:?}: expected ok {:?}, got Err({e})",
                    case.get("ok")
                )),
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ok_cases} ok, {err_cases} errors");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // Guard against the harness silently decaying to zero coverage.
    assert!(total >= 200, "only {total} recorded cases replayed");
}
