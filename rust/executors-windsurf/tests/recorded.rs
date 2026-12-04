//! Replay the rust-anything recorded corpus (`cases.jsonl`, generated
//! against the JS original) through the typed API.
//!
//! `resolveWsModelId`/`decodeCompletionChunk` return `Result<Value, _>`;
//! `grpcWebFrame` returns `Result<Vec<u8>, _>` — its recorded `ok` is
//! the `{"$bytes":[…]}` `Uint8Array` marker, re-encoded for comparison.
//! `port::` honors wire markers in args verbatim. Error strings keep
//! the port's JS-style `<Name>Error: ` prefix; the recording stores
//! the bare `Error.message`.

use executors_windsurf::{decode_completion_chunk, grpc_web_frame, resolve_ws_model_id};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Strip a leading `<Name>Error: ` prefix.
fn js_error_message(e: &str) -> &str {
    if let Some((head, tail)) = e.split_once(": ")
        && head.ends_with("Error")
    {
        return tail;
    }
    e
}

/// Re-encode `Vec<u8>` into the recorder's `{"$bytes":[…]}` marker.
fn bytes_marker(bytes: &[u8]) -> Value {
    Value::Object(serde_json::Map::from_iter([(
        "$bytes".to_string(),
        Value::Array(bytes.iter().map(|b| Value::from(*b)).collect()),
    )]))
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
        let fn_name = case.get("fn").and_then(Value::as_str).unwrap_or("");

        // Normalize every result to Result<Value, String>.
        let actual: Result<Value, String> = match fn_name {
            "resolveWsModelId" if !args.is_empty() => resolve_ws_model_id(&args[0]),
            "grpcWebFrame" if !args.is_empty() => {
                grpc_web_frame(&args[0]).map(|b| bytes_marker(&b))
            }
            "decodeCompletionChunk" if !args.is_empty() => {
                decode_completion_chunk(&args[0])
            }
            other => {
                skipped += 1;
                eprintln!("unknown fn {other}");
                continue;
            }
        };
        ran += 1;

        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match &actual {
                Err(e) if js_error_message(e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match &actual {
                Ok(v) if *v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran > 0, "no recorded cases replayed");
}
