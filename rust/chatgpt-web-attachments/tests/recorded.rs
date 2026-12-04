//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `isChatGptWebAttachmentContentPart` replays fully through the typed
//! [`is_attachment_content_part`] — it takes the wire-`Value` and
//! preserves the JS `typeof`/property coercion.
//!
//! `extractChatGptWebAttachmentSources` replays through
//! [`port::extract_chat_gpt_web_attachment_sources`] because the
//! recorded corpus includes the JS TypeError for non-Array truthy
//! `messages` — a failure mode the typed `&[Value]` API cannot express
//! (a Rust slice is always a real array). Array/falsy args produce the
//! same results either way.

use chatgpt_web_attachments::{is_attachment_content_part, port};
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
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = args.first().cloned().unwrap_or(Value::Null);

        match fname {
            "isChatGptWebAttachmentContentPart" => {
                let want = match case.get("ok").and_then(Value::as_bool) {
                    Some(b) => b,
                    None => {
                        skipped += 1;
                        continue;
                    }
                };
                ran += 1;
                let got = is_attachment_content_part(&arg);
                if got != want {
                    mismatches.push(format!(
                        "isChatGptWebAttachmentContentPart({arg:?}): expected {want}, got {got}"
                    ));
                }
            }
            "extractChatGptWebAttachmentSources" => {
                ran += 1;
                match port::extract_chat_gpt_web_attachment_sources(arg.clone()) {
                    Ok(v) => {
                        let want = case
                            .get("ok")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default();
                        let got = v.as_array().cloned().unwrap_or_default();
                        if got != want {
                            mismatches.push(format!(
                                "extractChatGptWebAttachmentSources({arg:?}): expected {want:?}, got {got:?}"
                            ));
                        }
                    }
                    Err(e) => {
                        let want = case.get("error").and_then(Value::as_str).unwrap_or("");
                        if !e.contains(want) {
                            mismatches.push(format!(
                                "extractChatGptWebAttachmentSources({arg:?}): expected error {want:?}, got {e:?}"
                            ));
                        }
                    }
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 20, "only {ran}/{total} recorded cases replayed");
}
