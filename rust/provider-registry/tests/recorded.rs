//! Replay the rust-anything recorded corpus (`cases.jsonl`, 238 cases
//! generated against the JS original) through the typed API.
//!
//! - `wantsThinkingSummaries(body)` and `resolveProvider(entry)` take
//!   `&Value` — every recorded JSON arg replays verbatim, including
//!   `{"$undefined":true}` markers (kept falsy/spread-nothing parity).
//! - `selectAnthropicBeta(model, body)`: `model` replays when it is a
//!   JSON string or `undefined`-marker/absent (`None`); `body` replays
//!   as `Option<&Value>` (`undefined` marker/absent → `None`).
//!   Non-string models are `String()`-coerced in JS → skipped.
//!   `resolveProvider` reads `FETCH_CONNECT_TIMEOUT_MS` from env —
//!   recorded with the default (unset) → `timeoutMs: 60000`.

use serde_json::Value;
use provider_registry::{resolve_provider, select_anthropic_beta, wants_thinking_summaries};

const CASES: &str = include_str!("../cases.jsonl");

/// `{"$undefined":true}` or absent → `None`; `Value` → `Some`.
fn opt_value(v: Option<&Value>) -> Option<Option<Value>> {
    match v {
        None => Some(None),
        Some(o)
            if o.as_object()
                .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined")) =>
        {
            Some(None)
        }
        Some(v) => Some(Some(v.clone())),
    }
}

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
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };

        match fn_name {
            "wantsThinkingSummaries" => {
                replayed += 1;
                let got = Value::Bool(wants_thinking_summaries(
                    args.first().unwrap_or(&Value::Null),
                ));
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "resolveProvider" => {
                replayed += 1;
                let got = resolve_provider(args.first().unwrap_or(&Value::Null));
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "selectAnthropicBeta" => {
                let model = match args.first() {
                    None => Some(None),
                    Some(Value::String(s)) => Some(Some(s.clone())),
                    Some(o)
                        if o.as_object().is_some_and(|m| {
                            m.len() == 1 && m.contains_key("$undefined")
                        }) =>
                    {
                        Some(None)
                    }
                    _ => None, // JS String() coercion — unrepresentable
                };
                let body = opt_value(args.get(1));
                let (Some(model), Some(body)) = (model, body) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = Value::String(select_anthropic_beta(
                    model.as_deref(),
                    body.as_ref(),
                ));
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 200, "only {replayed} cases replayed");
}
