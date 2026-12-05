//! Replay the rust-anything recorded corpus (`cases.jsonl`, 53 cases) through
//! the real typed API.
//!
//! Skipped (counted) case classes — all documented as intentional divergences
//! in `src/lib.rs`:
//! - wire-marker objects anywhere in args or expected results (transport
//!   encodings such as `$undefined`, `$utf16`, `$bytes`, `$map`);
//! - non-object arguments and the `null` destructure TypeError (outside the
//!   `InjectInput` domain; the `napi-compat` scaffold still handles them);
//! - truthy non-array `messages` given as a wire marker (`Uint8Array.map` is
//!   the identity in JS; unrepresentable in plain JSON).
//!
//! `error` cases that are representable (plain object/string/array `messages`)
//! are replayed and asserted against the bare V8 message.

use reasoninginjector_rs::{InjectInput, inject_reasoning_content};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined",
    "$num",
    "$bigint",
    "$date",
    "$utf16",
    "$map",
    "$set",
    "$bytes",
    "$buffer",
    "$aliasproto",
];

/// JS `String(v)` / `ToPropertyKey` coercions for non-string scalar and array
/// values. Only plain strings are in the typed API domain; these cases are
/// counted as skipped coercions rather than replayed.
fn coerces(value: &Value) -> bool {
    match value {
        Value::String(_) => false,
        Value::Array(_) => true,
        Value::Object(_) => !contains_marker(value),
        _ => true,
    }
}

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if o.len() == 1
                && o.keys()
                    .next()
                    .is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
            {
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
    let mut skipped_unrepresentable = 0usize;
    let mut skipped_coercion = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        assert_eq!(case["fn"], "injectReasoningContent");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 1);
        let arg = &args[0];

        // Wire markers in args or expected results have no plain-JSON
        // counterpart in the typed domain.
        if contains_marker(arg) || case.get("ok").is_some_and(contains_marker) {
            skipped_unrepresentable += 1;
            continue;
        }
        let body = arg.as_object().and_then(|o| o.get("body"));
        let is_coercion = arg.as_object().is_some_and(|o| {
            o.get("provider").is_some_and(coerces) || o.get("model").is_some_and(coerces)
        }) || body.is_some_and(|b| {
            b.as_object()
                .and_then(|o| o.get("extra_body"))
                .is_some_and(|eb| !eb.is_object() && !eb.is_null())
                || b.as_object()
                    .and_then(|o| o.get("extra_body"))
                    .and_then(|eb| eb.get("thinking"))
                    .is_some_and(|thinking| !thinking.is_object() && !thinking.is_null())
        });
        if is_coercion {
            skipped_coercion += 1;
            continue;
        }
        let Some(input) = InjectInput::from_value(arg) else {
            // Non-object argument / null destructure TypeError.
            skipped_unrepresentable += 1;
            continue;
        };

        replayed += 1;
        let actual = match inject_reasoning_content(&input) {
            Ok(r) => r.into_body(),
            Err(e) => Value::String(e),
        };
        let expected = case
            .get("ok")
            .cloned()
            .or_else(|| {
                // The harness records V8's bare message; the Rust API returns
                // the fully-qualified "TypeError: …" form (unit-tested).
                case.get("error")
                    .map(|e| Value::String(format!("TypeError: {}", e.as_str().unwrap())))
            })
            .expect("case has ok or error");
        if actual != expected {
            mismatches += 1;
            eprintln!("MISMATCH input={arg:?} expected={expected} got={actual}");
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_unrepresentable={skipped_unrepresentable} skipped_coercion={skipped_coercion} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(
        replayed >= 25,
        "too few recorded cases replayed ({replayed}/{total})"
    );
}
