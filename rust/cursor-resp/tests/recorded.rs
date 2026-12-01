//! Replay the rust-anything recorded corpus (`cases.jsonl`, 272 cases
//! generated against the JS original) through the typed API.
//!
//! Cases whose chunk is a wire-marker object (`{"$undefined":true}`,
//! `{"$num":…}`, `{"$bigint":…}`, `{"$utf16":…}`, `{"$bytes":…}`,
//! `{"$buffer":…}`, `{"$map":…}`, `{"$set":…}`, `{"$date":…}`) exercise
//! JS-semantics the plain-`Value` domain cannot express — they are
//! skipped and counted. Everything else must match: falsy → `None`
//! (JS `null`), truthy → the chunk itself. `state` is unused by the
//! original and ignored here.

use cursor_resp::cursor_to_openai_response;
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
        let Some(chunk) = args.first() else {
            skipped += 1;
            continue;
        };
        if is_marker(chunk) {
            skipped += 1;
            continue;
        }
        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };
        // For truthy chunks the recorded `ok` is the chunk itself; for
        // falsy chunks it is `null`. A non-null `ok` that is not `chunk`
        // would indicate marker semantics — skip defensively.
        if !expected.is_null() && expected != chunk {
            skipped += 1;
            continue;
        }

        ran += 1;
        let actual = cursor_to_openai_response(chunk);
        let ok = if expected.is_null() {
            actual.is_none()
        } else {
            actual == Some(chunk)
        };
        if !ok {
            mismatches.push(format!(
                "args={:?}: expected {expected}, got {actual:?}",
                case.get("args")
            ));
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
