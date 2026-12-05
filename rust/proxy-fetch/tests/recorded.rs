//! Replay the rust-anything recorded corpus (`cases.jsonl`, 27 cases
//! generated against the JS original) through the typed API.
//!
//! Recorded args are the raw JS values (the wrapper's
//! `staleSocketErrorData` snapshot shape for objects, primitives
//! otherwise). Decode: plain JSON object → `SocketError` (recursively for
//! object `cause`s); anything else → `None` (non-objects always yield
//! `false`, verified). Wire-marker objects and `error` recordings are
//! skipped.

use proxy_fetch::{is_stale_socket_error, SocketError};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// `true` for single-key wire-marker objects (`$num`, `$utf16`, …).
fn is_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
}

fn contains_marker(v: &Value) -> bool {
    is_marker(v)
        || v.as_array().is_some_and(|a| a.iter().any(contains_marker))
        || v.as_object()
            .is_some_and(|o| o.values().any(contains_marker))
}

/// Decode a recorded argument into `Option<SocketError>`.
/// `None` = JS non-object input → typed `None`.
/// `Err(())` = contains wire markers → skip the case.
fn decode(v: &Value) -> Result<Option<SocketError>, ()> {
    if contains_marker(v) {
        return Err(());
    }
    let Value::Object(o) = v else {
        return Ok(None);
    };
    let field = |key: &str| o.get(key).cloned();
    let cause = match field("cause") {
        // Non-object causes contribute nothing (documented divergence:
        // identical to absent).
        Some(c) if c.is_object() => decode(&c)?.map(Box::new),
        _ => None,
    };
    Ok(Some(SocketError {
        name: field("name"),
        message: field("message"),
        code: field("code"),
        cause,
    }))
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        let Some(arg) = args.first() else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok").and_then(Value::as_bool) else {
            skipped += 1;
            continue;
        };
        let input = match decode(arg) {
            Ok(i) => i,
            Err(()) => {
                skipped += 1;
                continue;
            }
        };
        replayed += 1;
        let actual = is_stale_socket_error(input.as_ref());
        if actual != expected {
            mismatches.push(format!("{case} → got {actual}, want {expected}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 20, "only {replayed} cases replayed");
}
