//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! Every recorded arg is a non-string JSON value, so all cases hit the
//! JS guard `typeof sseText !== "string" || !sseText.trim()` →
//! `"ChatGPT Web direct conversation returned an empty stream"`. The
//! typed `&str` API cannot express non-string inputs, so the corpus
//! replays through [`port::parse_chat_gpt_web_direct_conversation`],
//! the verified engine in the default build (string args would take
//! the identical path — see `tests/unit.rs`).

use chatgpt_web_browser_session::port;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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
        if fname != "parseChatGptWebDirectConversation" {
            skipped += 1;
            continue;
        }
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = args.first().cloned().unwrap_or(Value::Null);
        ran += 1;
        match port::parse_chat_gpt_web_direct_conversation(arg.clone()) {
            Ok(v) => {
                let want = case.get("ok").cloned().unwrap_or(Value::Null);
                if v != want {
                    mismatches.push(format!(
                        "parseChatGptWebDirectConversation({arg:?}): expected ok {want:?}, got {v:?}"
                    ));
                }
            }
            Err(e) => {
                let want = case.get("error").and_then(Value::as_str).unwrap_or("");
                if !e.contains(want) {
                    mismatches.push(format!(
                        "parseChatGptWebDirectConversation({arg:?}): expected error {want:?}, got {e:?}"
                    ));
                }
            }
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 10, "only {ran}/{total} recorded cases replayed");
}
