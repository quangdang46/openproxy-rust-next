//! Replay of the rust-anything `cases.jsonl` oracle corpus through the
//! typed API (docs/migration/real-crate-migration.md §5).
//!
//! Corpus: 12 cases, all `parseChatGptWebEncodedItem`. 11 are non-string
//! argument TypeError recordings — unrepresentable in the `&str` API
//! (documented `INTENTIONAL_CHANGE` divergence). The single string case
//! (`"x"` → `[]`) replays.
//!
//! `decoderInit`/`decoderSnapshot`/`decoderIngest` have no recorded cases
//! (the JS class boundary was `js_only`); their behavior is covered by
//! `tests/unit.rs`.

use chatgptwebdelta_rs::parse_chatgpt_web_encoded_item;
use serde_json::Value;

#[test]
fn recorded_cases_replay() {
    let corpus = include_str!("../cases.jsonl");
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = 0usize;

    for line in corpus.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).unwrap();
        let fn_name = case["fn"].as_str().unwrap();
        let args = case["args"].as_array().unwrap();

        // Only the string-argument path of the SSE parser is representable.
        let Some(arg) = args.first() else {
            skipped += 1;
            continue;
        };
        let input = match arg {
            // Marker-carrying strings decode back to text; lone-surrogate
            // $utf16 markers cannot round-trip through &str — skip them.
            Value::String(s) => s.clone(),
            Value::Object(o) if o.len() == 1 => {
                if let Some(units) = o.get("$utf16").and_then(Value::as_array) {
                    let u16s: Option<Vec<u16>> = units
                        .iter()
                        .map(|u| u.as_u64().and_then(|n| u16::try_from(n).ok()))
                        .collect();
                    match u16s.and_then(|u| String::from_utf16(&u).ok()) {
                        Some(s) => s,
                        None => {
                            skipped += 1;
                            continue;
                        }
                    }
                } else {
                    skipped += 1;
                    continue;
                }
            }
            _ => {
                skipped += 1;
                continue;
            }
        };

        if fn_name != "parseChatGptWebEncodedItem" {
            skipped += 1;
            continue;
        }

        let events = parse_chatgpt_web_encoded_item(&input);
        // Expected `ok` is an array of {event,data,(json),done} objects.
        // `data`/`event` cross the wire as plain strings or $utf16 markers;
        // compare via serde_json for the JSON-representable subset.
        let Some(expected) = case.get("ok") else {
            // Recorded JS throw — the typed API cannot throw here.
            skipped += 1;
            continue;
        };
        let expected = expected.clone();
        let actual = serde_json::to_value(&events).unwrap();
        if actual == expected {
            replayed += 1;
        } else {
            mismatches += 1;
            eprintln!("MISMATCH fn={fn_name} input={input:?}\n  expected={expected}\n  actual={actual}");
        }
    }

    eprintln!("recorded: total={total} replayed={replayed} skipped={skipped} mismatches={mismatches}");
    assert_eq!(mismatches, 0);
    assert!(replayed >= 1, "expected at least the \"x\" → [] case to replay");
}
