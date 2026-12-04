//! Replay of the rust-anything `cases.jsonl` oracle corpus (1 812 cases)
//! through the typed API (docs/migration/real-crate-migration.md §5).
//!
//! Only the two converted exports replay — `hasOpenToolCallMarkup` and
//! `stripClientToolManifest`. The other five exports
//! (`buildToolRegistry`, `buildClientToolManifest`, `buildGrokMessage`,
//! `mapNativeToolCard`, `parseClientToolCallMarkup`) are documented
//! remainder: arbitrary JSON registry shapes + the nondeterministic
//! `crypto.randomUUID()` fallback — they stay behind `napi-compat`.
//!
//! Within the converted exports, non-string args are skipped: the JS
//! originals apply `ToString`/truthiness coercion (numbers, arrays,
//! objects) which the typed `&str` API deliberately does not reproduce.
//! Recorded JS throws (no `ok`) are likewise skipped — the typed API is
//! infallible for string inputs.

use grok_web_tools_rs::{has_open_tool_call_markup, strip_client_tool_manifest};
use serde_json::Value;

fn string_arg(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) if o.len() == 1 => {
            // {"$utf16":[...]} — replay only when well-formed (a lone
            // surrogate could never come out of a Rust &str anyway).
            let units: Vec<u16> = o
                .get("$utf16")?
                .as_array()?
                .iter()
                .map(|u| u.as_u64().and_then(|n| u16::try_from(n).ok()))
                .collect::<Option<_>>()?;
            String::from_utf16(&units).ok()
        }
        _ => None,
    }
}

fn units_of_expected(v: &Value) -> Option<Vec<u16>> {
    match v {
        Value::String(s) => Some(s.encode_utf16().collect()),
        _ => None, // $utf16 result ⇒ lone surrogates ⇒ unrepresentable
    }
}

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
        let expected = match case.get("ok") {
            Some(v) => v.clone(),
            None => {
                skipped += 1; // recorded JS throw — typed API is infallible
                continue;
            }
        };

        let actual: Option<Value> = (|| {
            match fn_name {
                "hasOpenToolCallMarkup" => {
                    let s = string_arg(args.first()?)?;
                    Some(Value::Bool(has_open_tool_call_markup(&s)))
                }
                "stripClientToolManifest" => {
                    let s = string_arg(args.first()?)?;
                    let out = strip_client_tool_manifest(&s);
                    let units: Vec<u16> = out.encode_utf16().collect();
                    // Mirror js::utf16_string: plain string when
                    // well-formed (always true for &str output).
                    Some(Value::String(String::from_utf16(&units).ok()?))
                }
                _ => return None, // documented remainder — scaffold/JS only
            }
        })();

        match actual {
            None => skipped += 1,
            Some(act) => {
                let _ = units_of_expected; // kept for clarity of intent
                if act == expected {
                    replayed += 1;
                } else {
                    mismatches += 1;
                    if mismatches <= 10 {
                        eprintln!(
                            "MISMATCH {fn_name} args={}\n  expected={expected}\n  actual={act}",
                            serde_json::to_string(args).unwrap()
                        );
                    }
                }
            }
        }
    }

    eprintln!("recorded: total={total} replayed={replayed} skipped={skipped} mismatches={mismatches}");
    assert_eq!(mismatches, 0);
    // ~61 cases belong to the two converted exports; string-arg subset
    // is the honest replayable count.
    assert!(replayed >= 20, "expected replay coverage, got {replayed}");
}
