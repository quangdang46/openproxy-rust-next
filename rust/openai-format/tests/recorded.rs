//! Replay the rust-anything recorded corpus (`cases.jsonl`, 102 cases
//! generated against the JS original `filterToOpenAIFormat`).
//!
//! - `args[0]` is `body` (`&mut Value`); `args[1]` (when present) is
//!   `opts` — absent maps to `None` (JS `undefined` → `{}` default).
//! - Expected `ok` is the mutated body; the typed API mutates `body`
//!   in place, so we compare the post-call `body`.
//! - Expected `error` strings are V8 messages without the
//!   `TypeError: ` prefix; port errors keep the prefix — stripped
//!   before comparing.
//! - Wire markers anywhere skip the case.

use openai_format::filter_to_open_ai_format;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
    "$aliasproto", "$function",
];

fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
    })
}

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if is_marker(v) {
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
    let mut skipped_marker = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        assert_eq!(case["fn"], "filterToOpenAIFormat");
        let args = case["args"].as_array().expect("args array");
        assert!(!args.is_empty() && args.len() <= 2);

        if contains_marker(&case["args"]) {
            skipped_marker += 1;
            continue;
        }

        replayed += 1;
        let mut body = args[0].clone();
        let opts = args.get(1);
        let result = filter_to_open_ai_format(&mut body, opts);

        match (case.get("error"), result) {
            (Some(expected), Err(e)) => {
                let got = e.strip_prefix("TypeError: ").unwrap_or(&e);
                let want = expected.as_str().unwrap_or("");
                if got != want {
                    mismatches += 1;
                    eprintln!("MISMATCH args={args:?} error got={got:?} want={want:?}");
                }
            }
            (None, Ok(())) => {
                if body != case["ok"] {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH args={args:?}\n  got  {}\n  want {}",
                        body, case["ok"]
                    );
                }
            }
            (Some(e), Ok(())) => {
                mismatches += 1;
                eprintln!("MISMATCH args={args:?} expected error {e}, got Ok body={body}");
            }
            (None, Err(e)) => {
                mismatches += 1;
                eprintln!("MISMATCH args={args:?} expected ok, got error {e}");
            }
            _ => {}
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} \
         mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
}
