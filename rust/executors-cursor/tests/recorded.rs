//! Replay the rust-anything recorded corpus (`cases.jsonl`, 239 cases
//! generated against the JS original) through the typed API.
//!
//! `encodeKvClientMessage` records its `Uint8Array` return as the wire
//! marker `{"$bytes":[...]}`; the typed API returns `Vec<u8>`, so that
//! marker is decoded and compared directly rather than skipped. Other
//! marker-bearing args (`$undefined`, `$num`, `$utf16`, …) are skipped
//! and counted — the typed API treats wire markers as ordinary objects
//! (documented divergence in `src/lib.rs`).

use executors_cursor::{bytes_to_value, encode_kv_client_message, is_agent_capable_request, tail_only_cursor_messages};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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

/// Extract `{"$bytes":[u8…]}` if present (the recorder's byte-array form).
fn as_bytes_marker(v: &Value) -> Option<Vec<u8>> {
    let o = v.as_object()?;
    if o.len() != 1 || !o.contains_key("$bytes") {
        return None;
    }
    Some(
        o["$bytes"]
            .as_array()?
            .iter()
            .map(|b| b.as_u64().map(|n| n as u8))
            .collect::<Option<Vec<u8>>>()?,
    )
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let fn_name = case["fn"].as_str().unwrap_or("");
        let args = case["args"].as_array().expect("args array").clone();

        if args.iter().any(contains_marker) {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        let mut check = |actual: Value| {
            let expected = &case["ok"];
            // $bytes in `ok` decodes to the byte array the typed API returned.
            if let Some(bytes) = as_bytes_marker(expected) {
                if bytes_to_value(&bytes) != actual {
                    mismatches += 1;
                    eprintln!("MISMATCH fn={fn_name} args={args:?} expected={expected} got={actual}");
                }
            } else if actual != *expected {
                mismatches += 1;
                eprintln!("MISMATCH fn={fn_name} args={args:?} expected={expected} got={actual}");
            }
        };

        match fn_name {
            "isAgentCapableRequest" => check(Value::Bool(is_agent_capable_request(&args[0]))),
            "encodeKvClientMessage" => check(bytes_to_value(&encode_kv_client_message(
                &args[0], &args[1], &args[2], &args[3],
            ))),
            "tailOnlyCursorMessages" => check(tail_only_cursor_messages(&args[0])),
            other => {
                mismatches += 1;
                eprintln!("UNKNOWN fn {other}");
            }
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed > 0, "no recorded cases replayed");
}
