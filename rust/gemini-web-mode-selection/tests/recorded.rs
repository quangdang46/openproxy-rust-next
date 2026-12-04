//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1 089 cases
//! generated against the JS original) through the typed API.
//!
//! Skipped-and-counted (documented divergences — see `src/lib.rs`):
//! - cases containing wire markers (`$`-prefixed single-key objects);
//! - `resolveGeminiModelMode` cases whose `modelId` arg is not a JSON
//!   string (the typed API takes `&str`; every non-string
//!   `ToPropertyKey` result misses the mode table — except array args
//!   that could join onto a prototype-member name, which are skipped as
//!   unrepresentable rather than approximated);
//! - `describeModeSelectionFailure` cases whose `reason` arg is not a
//!   JSON string — mapped to `""` instead, which is faithful: every
//!   non-string reason yields the fallback detail either way.
//!
//! `error` cases assert the typed API returns `Err` with the recorded
//! message; `ok` cases assert equality (`GeminiModelMode::to_value`
//! reproduces the recorded wire shape).

use gemini_web_mode_selection_rs::{
    describe_mode_selection_failure, resolve_gemini_model_mode,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire marker: an object whose
/// only key starts with `$` (e.g. `{"$undefined":…}`, `{"$num":…}`).
fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) {
                return true;
            }
            o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
        _ => false,
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut skipped_unrepresentable = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().expect("fn");
        let args = case["args"].as_array().expect("args array");

        if args.iter().any(contains_marker)
            || case.get("ok").is_some_and(contains_marker)
        {
            skipped_marker += 1;
            continue;
        }

        match f {
            "resolveGeminiModelMode" => {
                assert_eq!(args.len(), 1);
                let Some(model_id) = args[0].as_str() else {
                    skipped_unrepresentable += 1;
                    continue;
                };
                replayed += 1;
                let actual = resolve_gemini_model_mode(model_id).to_value();
                check(&case, actual, &mut mismatches);
            }
            "describeModeSelectionFailure" => {
                assert_eq!(args.len(), 2);
                // Non-string reasons always yield the fallback detail;
                // "" reproduces that faithfully.
                let reason = args[1].as_str().unwrap_or("");
                replayed += 1;
                match describe_mode_selection_failure(&args[0], reason) {
                    Ok(actual) => check(
                        &case,
                        Value::String(actual),
                        &mut mismatches,
                    ),
                    Err(e) => {
                        if case.get("error").and_then(Value::as_str) != Some(e.as_str()) {
                            mismatches += 1;
                            eprintln!(
                                "MISMATCH args={args:?} expected error={:?} got {e:?}",
                                case.get("error")
                            );
                        }
                    }
                }
            }
            other => panic!("unexpected fn {other}"),
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} skipped_unrepresentable={skipped_unrepresentable} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed > 0, "no recorded cases replayed");
}

fn check(case: &Value, actual: Value, mismatches: &mut usize) {
    if let Some(expected) = case.get("ok") {
        if actual != *expected {
            *mismatches += 1;
            eprintln!(
                "MISMATCH args={:?} expected={expected} got={actual}",
                case["args"]
            );
        }
    } else if let Some(expected_err) = case.get("error") {
        // `ok`-shaped callers never produce Err here; an error case
        // reaching this point means the typed API did not throw.
        *mismatches += 1;
        eprintln!(
            "MISMATCH args={:?} expected error={expected_err} got ok={actual}",
            case["args"]
        );
    }
}
