//! Replay the rust-anything `cases.jsonl` corpus (60 cases recorded
//! against `oracle.mjs`) through the typed API.
//!
//! Each case is decoded from the wire's `Value` representation into the
//! typed inputs. JS-only coercions that the typed API deliberately does
//! not model — non-string `sanitizeFunctionName`/`parseImageConfig`
//! receivers, non-string `uuidFromSeed` seeds — are counted as skips;
//! error recordings for string inputs are compared by message.

use executors_antigravity_rs::{
    is_image_model, parse_image_config, sanitize_function_name, strip_blacklisted, uuid_from_seed,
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

fn replay(case: &Value) -> Option<Result<Value, String>> {
    let name = case["fn"].as_str().expect("fn is a string");
    let args = case["args"].as_array().expect("args array");
    let arg = &args[0];
    match name {
        "sanitizeFunctionName" => Some(
            sanitize_function_name(arg)
                .map(|s| s.to_value())
                .map_err(|e| e),
        ),
        "stripBlacklisted" => Some(strip_blacklisted(arg.clone()).map_err(|e| e)),
        "isImageModel" => Some(Ok(Value::Bool(is_image_model(arg)))),
        "parseImageConfig" => Some(
            parse_image_config(arg)
                .map(|c| c.to_value())
                .map_err(|e| e),
        ),
        "uuidFromSeed" => {
            // The typed API is `&str`; JS `String(seed || "antigravity")`
            // coercions of arrays/objects/booleans stay in napi-compat.
            let s = match arg {
                Value::Null => None,
                Value::String(s) => Some(s.as_str()),
                Value::Number(n) if n.as_f64() == Some(0.0) => None,
                _ => return None,
            };
            Some(Ok(Value::String(uuid_from_seed(s))))
        }
        other => panic!("unknown recorded export {other}"),
    }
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
        if contains_marker(&case["args"]) || contains_marker(&case["ok"]) {
            skipped += 1;
            continue;
        }
        let Some(actual) = replay(&case) else {
            skipped += 1;
            continue;
        };
        replayed += 1;
        let matches = match (actual, &case["ok"], case.get("error")) {
            (Ok(v), expected, None) => v == *expected,
            (Err(message), _, Some(Value::String(expected))) => message == *expected,
            _ => false,
        };
        if !matches {
            mismatches += 1;
            eprintln!("MISMATCH {line}");
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed >= 50, "replay coverage decayed: {replayed}/{total}");
}
