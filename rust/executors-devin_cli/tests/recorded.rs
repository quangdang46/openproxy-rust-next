//! Replay all 271 rust-anything recorded cases through the real typed API.
//!
//! The corpus is plain JSON: `rpc` fuzz over arbitrary values, plus 12 cases
//! per other helper (mostly non-string receivers). Recorded throws carry an
//! `error` field; the real API reports the same bare V8 message in `Err`.
//! Wire-marker cases would be skipped — none occur in this corpus.

use executors_devin_cli::{
    build_prompt_text, extract_client_tool_results, extract_result_text, from_mcp_tool_name, rpc,
    to_mcp_tool_name,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
    "$aliasproto",
];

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

fn replay(name: &str, args: &[Value]) -> Value {
    match name {
        "rpc" => rpc(&args[0], &args[1], args.get(2))
            .map(Value::String)
            .unwrap_or(Value::Null),
        "toMcpToolName" => to_mcp_tool_name(args.first())
            .map(Value::String)
            .unwrap_or(Value::Null),
        "fromMcpToolName" => from_mcp_tool_name(args.first())
            .map(Value::String)
            .unwrap_or(Value::Null),
        "extractClientToolResults" => extract_client_tool_results(args.first())
            .map(|r| r.to_value())
            .unwrap_or(Value::Null),
        "buildPromptText" => build_prompt_text(args.first())
            .map(Value::String)
            .unwrap_or(Value::Null),
        "extractResultText" => extract_result_text(args.first())
            .map(Value::String)
            .unwrap_or(Value::Null),
        other => panic!("unknown recorded export {other}"),
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut mismatches = 0usize;
    let mut errors = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let name = case["fn"].as_str().expect("export name");
        let args = case["args"].as_array().expect("args array");
        if args.iter().any(contains_marker) {
            skipped_marker += 1;
            continue;
        }
        replayed += 1;
        let actual = match replay(name, args) {
            Ok(value) => value,
            Err(message) => {
                errors += 1;
                Value::Object(
                    std::iter::once(("error".to_string(), Value::String(message))).collect(),
                )
            }
        };
        let expected = case.get("ok").cloned().unwrap_or_else(|| {
            let message = case["error"].as_str().expect("recorded throw message");
            Value::Object(
                std::iter::once(("error".to_string(), Value::String(message.to_string()))).collect(),
            )
        });
        if actual != expected {
            mismatches += 1;
            eprintln!("MISMATCH {name} args={args} expected={expected} got={actual}");
        }
    }

    eprintln!("total={total} replayed={replayed} skipped_marker={skipped_marker} errors={errors} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed >= 250, "the corpus must not silently decay");
}
