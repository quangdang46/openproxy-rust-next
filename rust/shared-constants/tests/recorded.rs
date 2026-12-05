//! Replay the rust-anything recorded corpus (`cases.jsonl`, 212 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API covers `isSttTransport`, `isOpenAICompatibleProvider`,
//! `isAnthropicCompatibleProvider`, `isCustomEmbeddingProvider`,
//! `keyAccessDeniedMessage`, `getSkillRawUrl`, `getSkillBlobUrl` (string
//! args → string/bool results) and `getModelKind` (JSON args → JSON
//! result). Cases for the still-JS-side exports
//! (`getProviderModelsForMapping`, `buildManagedMcpServers`) are
//! skipped, as are non-string args to the string helpers (JS
//! `ToString`/`typeof` coercion — documented divergence) and recorded
//! JS throws.

use serde_json::Value;
use shared_constants::{
    get_model_kind, get_skill_blob_url, get_skill_raw_url, is_anthropic_compatible_provider,
    is_custom_embedding_provider, is_openai_compatible_provider, is_stt_transport,
    key_access_denied_message,
};

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(fn_name) = case.get("fn").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        // JS-side exports have no typed counterpart yet.
        if matches!(
            fn_name,
            "getProviderModelsForMapping" | "buildManagedMcpServers" | "isValidModel"
        ) {
            skipped += 1;
            continue;
        }
        let Some(expected) = case.get("ok") else {
            skipped += 1; // recorded JS throw
            continue;
        };

        if fn_name == "getModelKind" {
            let m = args.first().cloned().unwrap_or(Value::Null);
            let fallback = args.get(1).cloned().unwrap_or(Value::Null);
            replayed += 1;
            let got = get_model_kind(&m, fallback);
            // A JS `undefined` *result* is recorded as `ok: null`, while
            // the typed API returns the `{"$undefined":true}` fallback
            // arg verbatim — semantically the same value. Normalize.
            let undefined_marker =
                got.as_object().is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"));
            let got_norm = if undefined_marker { &Value::Null } else { &got };
            if got_norm != expected {
                mismatches.push(format!("{case}\n  got {got}, want {expected}"));
            }
            continue;
        }

        // String-arg helpers.
        let Some(arg) = args.first().and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let got: Value = match fn_name {
            "isSttTransport" => Value::Bool(is_stt_transport(arg)),
            "isOpenAICompatibleProvider" => Value::Bool(is_openai_compatible_provider(arg)),
            "isAnthropicCompatibleProvider" => {
                Value::Bool(is_anthropic_compatible_provider(arg))
            }
            "isCustomEmbeddingProvider" => Value::Bool(is_custom_embedding_provider(arg)),
            "keyAccessDeniedMessage" => Value::String(key_access_denied_message(arg)),
            "getSkillRawUrl" => Value::String(get_skill_raw_url(arg)),
            "getSkillBlobUrl" => Value::String(get_skill_blob_url(arg)),
            _ => {
                skipped += 1;
                continue;
            }
        };
        replayed += 1;
        if &got != expected {
            mismatches.push(format!("{case}\n  got {got}, want {expected}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 100, "only {replayed} cases replayed");
}
