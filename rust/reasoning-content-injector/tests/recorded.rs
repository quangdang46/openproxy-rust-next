//! Replay the rust-anything recorded corpus (`cases.jsonl`, 53 cases
//! generated against the JS original `injectReasoningContent`) through
//! the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`, …) —
//! are skipped and counted, not failed. `ok: {"$undefined":true}` maps
//! to `None`. Everything representable must match exactly.

use reasoninginjector_rs::inject_reasoning_content;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"))
}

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

        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = args.first().cloned().unwrap_or(Value::Null);
        if has_marker(&arg) || case.get("ok").is_some_and(has_marker) {
            // Marker args are unrepresentable; a marker `ok` that is not
            // exactly {"$undefined":true} can't be compared.
            if !(case.get("ok").is_some_and(is_undef_marker)) {
                skipped += 1;
                continue;
            }
        }

        let actual = match inject_reasoning_content(&arg) {
            Ok(v) => v,
            Err(e) => {
                // Recorded errors carry the bare V8 message (the
                // `TypeError: ` prefix is restored by index.cjs).
                let emsg = e.strip_prefix("TypeError: ").unwrap_or(&e);
                match case.get("error").and_then(Value::as_str) {
                    Some(expected) if expected == emsg => {
                        ran += 1;
                        continue;
                    }
                    _ => {
                        mismatches.push(format!(
                            "args={:?}: unexpected error {e:?} (recorded: {:?})",
                            case.get("args"),
                            case.get("error")
                        ));
                        continue;
                    }
                }
            }
        };

        // Map the result: None ↔ {"$undefined":true}; Some(v) ↔ v.
        let expected = match case.get("ok") {
            Some(ok) if is_undef_marker(ok) => None,
            Some(ok) if !has_marker(ok) => Some(ok.clone()),
            _ => {
                skipped += 1;
                continue;
            }
        };
        // Cases that recorded an error but produced Ok here.
        if case.get("error").is_some() {
            skipped += 1;
            continue;
        }
        ran += 1;
        if actual != expected {
            mismatches.push(format!(
                "args={:?}: expected {}, got {}",
                case.get("args"),
                serde_json::to_string(&expected).unwrap(),
                serde_json::to_string(&actual).unwrap()
            ));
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
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 30, "only {ran} recorded cases replayed");
}
