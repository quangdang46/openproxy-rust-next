//! Replay the rust-anything recorded corpus (`cases.jsonl`, 156 cases
//! generated against the JS original in `open-sse/providers/models/`)
//! through the typed API.
//!
//! - Cases with wire-marker objects (`$bytes`, `$utf16`, `$undefined`, …)
//!   in args or expected output are skipped and counted.
//! - Recorded errors must match the typed API's `Err` text (bare V8
//!   message, `TypeError: ` prefix tolerated on either side).

use models_rs::{
    derive_model_name, is_deep_seek_model, is_muse_spark_model,
    is_opencode_free_tier_model, model_kind, model_quota_family, model_strip,
    model_supported_formats, model_target_format, normalize_model, normalize_model_id,
    opencode_family_formats, with_codex_review_models,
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

fn strip_err_prefix(e: &str) -> &str {
    for p in ["TypeError: ", "RangeError: ", "URIError: "] {
        if let Some(r) = e.strip_prefix(p) {
            return r;
        }
    }
    e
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

        if args.iter().any(has_marker) {
            skipped += 1;
            continue;
        }
        let a0 = args.first().cloned().unwrap_or(Value::Null);

        let actual: Result<Value, String> = match fname {
            "withCodexReviewModels" => with_codex_review_models(&a0),
            "isMuseSparkModel" => Ok(Value::Bool(is_muse_spark_model(&a0))),
            "isDeepSeekModel" => Ok(Value::Bool(is_deep_seek_model(&a0))),
            "isOpencodeFreeTierModel" => Ok(Value::Bool(is_opencode_free_tier_model(&a0))),
            "opencodeFamilyFormats" => Ok(opencode_family_formats(&a0)
                .map(|f| f.to_value())
                .unwrap_or(Value::Null)),
            "deriveModelName" => Ok(derive_model_name(&a0)),
            "normalizeModelId" => Ok(normalize_model_id(&a0)),
            "normalizeModel" => normalize_model(&a0),
            "modelKind" => Ok(model_kind(&a0)),
            "modelQuotaFamily" => Ok(model_quota_family(&a0)),
            "modelStrip" => Ok(model_strip(&a0)),
            "modelTargetFormat" => Ok(model_target_format(&a0)),
            "modelSupportedFormats" => Ok(model_supported_formats(&a0)),
            _ => {
                skipped += 1;
                continue;
            }
        };

        let ok = case.get("ok");
        if ok.is_some_and(has_marker) {
            skipped += 1;
            continue;
        }

        match (actual, case.get("error"), ok) {
            (Err(e), Some(expected), _) => {
                let emsg = expected.as_str().unwrap_or("");
                if strip_err_prefix(&e) == strip_err_prefix(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname}: error mismatch: expected {emsg}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname}: unexpected error {e} (recorded ok={ok:?})"
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if &actual == ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname}: expected {}, got {actual}",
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
    assert!(ran >= 60, "only {ran} recorded cases replayed");
}
