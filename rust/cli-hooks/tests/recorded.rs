//! Replay the rust-anything recorded corpus (`cases.jsonl`, 211 cases
//! generated against the JS original) through the typed API.
//!
//! `summarizeNpmError` takes `stderr` (string, `undefined` → `""`) and
//! returns a string. Cases whose argument is a wire-marker object
//! (`{"$undefined":…}`, `{"$utf16":…}`, `{"$num":…}`, …) exercise
//! JS-semantics the plain-`&str` domain cannot express — they are
//! skipped and counted. Everything else must match `ok` exactly.

use cli_hooks::summarize_npm_error;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Single-key object whose only key starts with `$` — the wire-marker
/// encoding used by `index.cjs`/`cases.jsonl` for values JSON cannot
/// express.
fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$'))
    })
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

        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // `args` absent/empty ≡ JS call with no arguments → `undefined`.
        let arg = args.first();
        let stderr: Option<&str> = match arg {
            // `args` absent/empty ≡ JS call with no arguments → `undefined`;
            // an explicit `null` crosses the same `Option<String>` boundary
            // as `undefined` would not — treat recorded null as absent only
            // if the corpus uses it that way (it does not; kept for clarity).
            None => None,
            // `{"$undefined":true}` is JS `undefined` → the `""` default.
            Some(v) if v.as_object().is_some_and(|o| {
                o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
            }) =>
            {
                None
            }
            Some(v) if is_marker(v) => {
                skipped += 1;
                continue;
            }
            Some(Value::String(s)) => Some(s.as_str()),
            Some(Value::Null) => None,
            // Non-string scalars: the JS binding declares `stderr` a
            // string; a number/bool would fail napi coercion. Recorded
            // cases only carry strings — skip defensively.
            Some(_) => {
                skipped += 1;
                continue;
            }
        };

        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };
        let Some(expected_str) = expected.as_str() else {
            skipped += 1;
            continue;
        };

        ran += 1;
        match summarize_npm_error(stderr) {
            Ok(actual) if actual == expected_str => {}
            Ok(actual) => mismatches.push(format!(
                "args={:?}: expected {expected_str:?}, got {actual:?}",
                case.get("args")
            )),
            Err(e) => mismatches.push(format!(
                "args={:?}: expected {expected_str:?}, got Err({e})",
                case.get("args")
            )),
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (wire-marker JS semantics)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 100, "only {ran} recorded cases replayed");
}
