//! Replay the rust-anything recorded corpus (`cases.jsonl`, 950 cases
//! generated against the JS original in `open-sse/services/provider.js`)
//! through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`), `undefined` arguments (JS throws
//! a different `TypeError` than `null`), or thrown results that the
//! typed API cannot reproduce — are skipped and counted, not failed.
//! Everything representable must match the recorded output exactly.

use providerutils_rs::{
    detect_format, get_target_format, has_thinking_config,
    is_last_message_from_user, normalize_thinking_config,
    resolve_openai_compatible_api_type, resolve_transport,
};
use serde_json::Value;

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

/// Run one recorded case through the typed API. Returns
/// `Ok(Some(actual_json))` for a compared result, `Ok(None)` when the
/// case is unrepresentable (skip), or `Err(mismatch)`.
fn replay(case: &Value) -> Result<Option<Value>, String> {
    let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
    let args: Vec<Value> = case
        .get("args")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    // Marker args are unrepresentable in the plain-JSON domain.
    if args.iter().any(has_marker) {
        return Ok(None);
    }
    let a0 = args.first().cloned().unwrap_or(Value::Null);
    let a1 = args.get(1).cloned();

    let result: Result<Value, String> = match fname {
        "detectFormat" => detect_format(&a0).map(|s| Value::String(s)),
        "isLastMessageFromUser" => is_last_message_from_user(&a0).map(Value::Bool),
        "hasThinkingConfig" => has_thinking_config(&a0).map(Value::Bool),
        "normalizeThinkingConfig" => normalize_thinking_config(&a0),
        "resolveOpenAICompatibleApiType" => resolve_openai_compatible_api_type(
            &a0,
            a1.as_ref().unwrap_or(&Value::Null),
        )
        .map(|t| Value::String(t.as_str().to_string())),
        "getTargetFormat" => get_target_format(
            &a0,
            a1.as_ref().unwrap_or(&Value::Null),
        )
        .map(|s| Value::String(s)),
        "resolveTransport" => resolve_transport(
            &a0,
            a1.as_ref().unwrap_or(&Value::Null),
        )
        .map(|o| o.unwrap_or(Value::Null)),
        _ => return Ok(None),
    };

    match (result, case.get("error"), case.get("ok")) {
        (Err(e), Some(expected), _) => {
            // Recorded errors carry the bare V8 message.
            let emsg = e.strip_prefix("TypeError: ").unwrap_or(&e);
            if expected.as_str() == Some(emsg) {
                Ok(Some(Value::Null)) // matched error — counted as replayed
            } else {
                Err(format!(
                    "{fname} args={args:?}: error mismatch: expected {expected}, got {e}"
                ))
            }
        }
        (Err(e), None, _) => Err(format!(
            "{fname} args={args:?}: unexpected error {e} (recorded ok={:?})",
            case.get("ok")
        )),
        (Ok(actual), Some(_), _) => Err(format!(
            "{fname} args={args:?}: recorded error but got ok {actual}"
        )),
        (Ok(actual), None, Some(ok)) => {
            if has_marker(ok) {
                return Ok(None);
            }
            if &actual == ok {
                Ok(Some(actual))
            } else {
                Err(format!(
                    "{fname} args={args:?}: expected {}, got {actual}",
                    serde_json::to_string(ok).unwrap()
                ))
            }
        }
        (Ok(_), None, None) => Ok(None),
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
        match replay(&case) {
            Ok(Some(_)) => ran += 1,
            Ok(None) => skipped += 1,
            Err(m) => mismatches.push(m),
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
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 500, "only {ran} recorded cases replayed");
}
