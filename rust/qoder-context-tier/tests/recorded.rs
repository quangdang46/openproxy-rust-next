//! Replay the rust-anything recorded corpus (`cases.jsonl`, 239 cases
//! generated against the JS original in
//! `open-sse/shared/qoder/contextTier.js`) through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`, `$aliasproto`) — or the
//! unrepresentable `options: null` TypeError (only thrown when tiers
//! exist) are skipped and counted, not failed. Everything
//! representable must match the recorded output exactly.

use contexttier_rs::{
    TierOptions, estimate_qoder_prompt_tokens, get_qoder_context_tiers,
    parse_tier_token_count, resolve_qoder_context_tier,
};
use serde_json::{Value, json};

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire-marker object
/// (single-key object whose key starts with `$`).
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

/// Integer-valued f64 → JSON integer (recorded `ok`s are ints).
fn num_val(f: f64) -> Value {
    if f.is_finite() && f.fract() == 0.0 && f >= i64::MIN as f64 && f <= i64::MAX as f64 {
        Value::from(f as i64)
    } else {
        serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
    }
}

/// Build `TierOptions` from a recorded plain-JSON `options` argument.
/// `None` arg models JS `undefined`/absent; `Some(Err(()))` marks the
/// unrepresentable `null` case (TypeError only when tiers exist —
/// handled by the caller).
fn to_options(arg: Option<&Value>) -> Result<Option<TierOptions<'_>>, ()> {
    match arg {
        None => Ok(None),
        Some(Value::Null) => Err(()),
        Some(Value::Object(o)) => Ok(Some(TierOptions {
            preference: o.get("preference"),
            headroom: o.get("headroom").and_then(|h| match h {
                Value::Number(n) => n.as_f64(),
                _ => None,
            }),
        })),
        // Primitives/arrays: `options.preference`/`headroom` read as
        // undefined → defaults.
        Some(_) => Ok(Some(TierOptions::default())),
    }
}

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

        if args.iter().any(has_marker) {
            skipped += 1;
            continue;
        }

        let actual: Result<Value, String> = match fname {
            "parseTierTokenCount" => Ok(num_val(parse_tier_token_count(&arg0))),
            "getQoderContextTiers" => Ok(Value::Array(
                get_qoder_context_tiers(&arg0)
                    .iter()
                    .map(|t| t.to_value())
                    .collect(),
            )),
            "estimateQoderPromptTokens" => {
                // Missing arg = JS `undefined` → destructures to the
                // `{}` default (only literal `null` throws).
                let prompt = if args.is_empty() {
                    json!({})
                } else {
                    arg0.clone()
                };
                estimate_qoder_prompt_tokens(&prompt).map(num_val)
            }
            "resolveQoderContextTier" => {
                // Missing prompt arg = JS `undefined` → `{}` default.
                let arg1 = args
                    .get(1)
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let arg2 = args.get(2).cloned();
                match to_options(arg2.as_ref()) {
                    Ok(opts) => resolve_qoder_context_tier(&arg0, &arg1, opts.as_ref())
                        .map(|r| r.map(|x| x.to_value()).unwrap_or(Value::Null)),
                    Err(()) => {
                        // `options: null` → TypeError only when tiers
                        // exist; empty tiers → early `null` (replayable).
                        if get_qoder_context_tiers(&arg0).is_empty() {
                            resolve_qoder_context_tier(&arg0, &arg1, None)
                                .map(|r| r.map(|x| x.to_value()).unwrap_or(Value::Null))
                        } else {
                            skipped += 1;
                            continue;
                        }
                    }
                }
            }
            _ => {
                skipped += 1;
                continue;
            }
        };

        match (actual, case.get("error"), case.get("ok")) {
            (Err(e), Some(expected), _) => {
                let emsg = e.strip_prefix("TypeError: ").unwrap_or(&e);
                if expected.as_str() == Some(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={args:?}: error mismatch: expected {expected}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname} args={args:?}: unexpected error {e} (recorded ok={:?})",
                case.get("ok")
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname} args={args:?}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if has_marker(ok) {
                    skipped += 1;
                } else if &actual == ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={args:?}: expected {}, got {actual}",
                        serde_json::to_string(ok).unwrap()
                    ));
                }
            }
            (Ok(_), None, None) => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only values)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 100, "only {ran} recorded cases replayed");
}
