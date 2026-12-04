//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! port layer.
//!
//! All five exports take raw JS values (`unknown`/JSON) — the recorded
//! args include non-string/non-object shapes whose JS `typeof`/property
//! semantics the typed wrappers cannot express — so every case replays
//! through [`port`], the verified engine in the default build. The
//! typed API delegates to the same functions, so coverage is identical
//! for the representable subset.

use chatgpt_web_adapter::port;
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
        let arg0 = args.first().cloned().unwrap_or(Value::Null);
        let arg0_dbg = format!("{arg0:?}");

        let result: Result<Value, String> = match fname {
            "normalizeChatGptWebStorageState" => {
                port::normalize_chat_gpt_web_storage_state(arg0.clone())
            }
            "chatGptWebStorageStateFromCookieHeader" => {
                port::chat_gpt_web_storage_state_from_cookie_header(arg0.clone())
            }
            "prepareChatGptWebBrowserRequest" => {
                let arg1 = args.get(1).cloned().unwrap_or(Value::Null);
                port::prepare_chat_gpt_web_browser_request(arg0.clone(), arg1)
            }
            "resolveChatGptWebPluginHints" => {
                port::resolve_chat_gpt_web_plugin_hints(arg0.clone())
            }
            "readStorageState" => port::read_storage_state(arg0.clone()),
            _ => {
                skipped += 1;
                continue;
            }
        };
        ran += 1;

        match result {
            Ok(v) => {
                let want = case.get("ok").cloned().unwrap_or(Value::Null);
                if v != want {
                    mismatches.push(format!(
                        "{fname}({arg0_dbg}): expected ok {want:?}, got {v:?}"
                    ));
                }
            }
            Err(e) => {
                let want = case.get("error").and_then(Value::as_str).unwrap_or("");
                if !e.contains(want) {
                    mismatches.push(format!(
                        "{fname}({arg0_dbg}): expected error {want:?}, got {e:?}"
                    ));
                }
            }
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 130, "only {ran}/{total} recorded cases replayed");
}
