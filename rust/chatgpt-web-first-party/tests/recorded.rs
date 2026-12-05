//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! port layer.
//!
//! All five exports take raw JS values — the corpus includes non-string
//! sources, non-iterable candidate lists, nullish signals, and arbitrary
//! selection shapes whose JS `typeof`/property/iterable semantics the
//! typed wrappers cannot express — so every case replays through
//! [`port`], the verified engine in the default build. The typed API
//! delegates to the same functions, so coverage is identical for the
//! representable subset.

use chatgpt_web_first_party::port;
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
            "parseChatGptWebFirstPartyModuleContract" => {
                port::parse_chat_gpt_web_first_party_module_contract(arg0.clone())
            }
            "collectChatGptWebFirstPartyAssetCandidates" => {
                let arg1 = args.get(1).cloned().unwrap_or(Value::Null);
                port::collect_chat_gpt_web_first_party_asset_candidates(arg0.clone(), arg1)
            }
            "extractChatGptWebFirstPartyAssetReferences" => {
                let arg1 = args.get(1).cloned().unwrap_or(Value::Null);
                port::extract_chat_gpt_web_first_party_asset_references(arg0.clone(), arg1)
            }
            "describeBridgeLoadFailure" => {
                port::describe_bridge_load_failure(arg0.clone())
            }
            "directModel" => port::direct_model(arg0.clone()),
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
    assert!(ran >= 200, "only {ran}/{total} recorded cases replayed");
}
