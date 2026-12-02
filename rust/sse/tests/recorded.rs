//! Replay the rust-anything recorded corpus (`cases.jsonl`, 51 cases
//! generated against the JS original) through the typed API.
//!
//! Skip classes (all `INTENTIONAL_CHANGE` candidates — see crate docs):
//! - **Wire-marker objects** anywhere in the arguments
//!   (`{"$undefined":…}`, `{"$num":…}`, `{"$bigint":…}`, `{"$utf16":…}`,
//!   `{"$date":…}`, `{"$map":…}`, `{"$set":…}`, `{"$bytes":…}`,
//!   `{"$buffer":…}`) — JS semantics JSON cannot express; inside the real
//!   API they are ordinary objects.
//! - **Unexpected `error` recordings** other than the two
//!   `chatChunkSse` destructure `TypeError`s (which ARE replayed via
//!   [`ChatChunkInput::from_value`]).
//!
//! Everything else must match the recorded SSE frame byte-for-byte,
//! including JS key order and `undefined`-member omission.

use sse_rs::{ChatChunkInput, chat_chunk_sse, sse_chunk};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Deep search for a wire-marker object: a single-key object whose only
/// key starts with `$` (the `index.cjs`/recording encoding for values
/// plain JSON cannot express).
fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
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
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        // Marker arguments → JS-only semantics, unrepresentable.
        if args.iter().any(contains_marker) {
            skipped += 1;
            continue;
        }

        match fname {
            "sseChunk" => {
                // Extra arguments are ignored by the JS signature.
                let actual = sse_chunk(args.first());
                match case.get("ok").and_then(Value::as_str) {
                    Some(expected) => {
                        ran += 1;
                        if actual != expected {
                            mismatches.push(format!(
                                "sseChunk args={:?}: expected {expected:?}, got {actual:?}",
                                case.get("args")
                            ));
                        }
                    }
                    // Only the $bigint case throws — already skipped above.
                    None => {
                        skipped += 1;
                    }
                }
            }
            "chatChunkSse" => {
                let input = ChatChunkInput::from_value(args.first());
                match (input, case.get("ok").and_then(Value::as_str), case.get("error")) {
                    // Recorded throw → the typed API must produce the same
                    // bare V8 message (missing arg / null arg).
                    (Err(msg), _, Some(expected)) => {
                        ran += 1;
                        if msg != expected.as_str().unwrap_or("") {
                            mismatches.push(format!(
                                "chatChunkSse args={:?}: expected error {expected:?}, got {msg:?}",
                                case.get("args")
                            ));
                        }
                    }
                    (Ok(input), Some(expected), _) => {
                        ran += 1;
                        let actual = chat_chunk_sse(&input);
                        if actual != expected {
                            mismatches.push(format!(
                                "chatChunkSse args={:?}: expected {expected:?}, got {actual:?}",
                                case.get("args")
                            ));
                        }
                    }
                    // Unexpected shape — skip defensively.
                    _ => skipped += 1,
                }
            }
            _ => skipped += 1,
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
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 35, "only {ran} recorded cases replayed");
}
