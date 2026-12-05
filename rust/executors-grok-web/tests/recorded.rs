//! Replay the 36 rust-anything recorded cases (`cases.jsonl`, generated
//! against the JS original) through the typed API.
//!
//! The corpus is shallow fuzz: non-object video args, non-JSON text and
//! non-iterable message values. Each case is decoded through the same
//! narrow JS-coercion surface the typed API models; cases that require
//! marker objects, iterable strings or JS throws are skipped and counted
//! (documented in `src/lib.rs`).

use executors_grok_web::{
    ChatMessage, GrokVideoInput, MessageContent, MessagePart, build_grok_video_payload,
    find_grok_video_url, parse_open_ai_messages,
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

fn decode_messages(v: &Value) -> Option<Vec<ChatMessage>> {
    let array = v.as_array()?;
    array
        .iter()
        .map(|msg| {
            let obj = msg.as_object()?;
            let role = obj.get("role").and_then(Value::as_str).map(str::to_string);
            let content = match obj.get("content") {
                Some(Value::String(s)) => Some(MessageContent::Text(s.clone())),
                Some(Value::Array(parts)) => Some(MessageContent::Parts(
                    parts
                        .iter()
                        .map(|p| {
                            let o = p.as_object()?;
                            Some(MessagePart {
                                part_type: o.get("type").and_then(Value::as_str).map(str::to_string),
                                text: o.get("text").and_then(Value::as_str).map(str::to_string),
                            })
                        })
                        .collect::<Option<Vec<_>>>()?,
                )),
                _ => None,
            };
            Some(ChatMessage { role, content })
        })
        .collect::<Option<Vec<_>>>()
}

fn replay(case: &Value) -> Option<(Value, Value)> {
    let name = case["fn"].as_str()?;
    let args = case["args"].as_array()?;
    if args.len() != 1 || contains_marker(&args[0]) {
        return None;
    }
    let expected = case.get("ok").cloned()?;
    let actual = match name {
        "buildGrokVideoPayload" => build_grok_video_payload(&GrokVideoInput::from_value(&args[0]))
            .to_value(),
        "findGrokVideoUrl" => find_grok_video_url(args[0].as_str()?)
            .map(|s| Value::String(s.to_string()))
            .unwrap_or(Value::Null),
        "parseOpenAIMessages" => {
            Value::String(parse_open_ai_messages(&decode_messages(&args[0])?))
        }
        _ => return None,
    };
    Some((actual, expected))
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        match replay(&case) {
            Some((actual, expected)) => {
                replayed += 1;
                if actual != expected {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH fn={} args={} expected={expected} got={actual}",
                        case["fn"], case["args"]
                    );
                }
            }
            None => skipped += 1,
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed >= 13, "only {replayed} cases replayed");
}
