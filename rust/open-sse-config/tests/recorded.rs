//! Replay the rust-anything recorded corpus (`cases.jsonl`, 2799 cases
//! generated against the JS original) through the typed API.
//!
//! `Value` args replay verbatim (wire markers understood). `String`
//! args replay only for JSON strings; `Option<String>` maps
//! string→`Some`, `$undefined`/`null`/missing→`None`; `Option<Value>`
//! maps `null`→`None`, else `Some`; `Option<f64>` maps number/`$num`→
//! `Some`, `$undefined`/`null`/missing→`None`. Unrepresentable args
//! skip the case. `error` records assert `Err` with the exact
//! `err.message` string.

use open_sse_config::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

fn arg(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

/// `Option<String>` coercion; outer `None` = unrepresentable.
fn opt_string(v: &Value) -> Option<Option<String>> {
    match v {
        Value::String(s) => Some(Some(s.clone())),
        Value::Null => Some(None),
        o if is_undef(o) => Some(None),
        _ => None,
    }
}

/// `Option<Value>` coercion (headers): `null` → `None`, else `Some`.
fn opt_value(v: &Value) -> Option<Option<Value>> {
    match v {
        Value::Null => Some(None),
        o if is_undef(o) => Some(Some(o.clone())),
        other => Some(Some(other.clone())),
    }
}

/// `Option<f64>` coercion (budget).
fn opt_f64(v: &Value) -> Option<Option<f64>> {
    match v {
        Value::Null => Some(None),
        o if is_undef(o) => Some(None),
        Value::Number(n) => n.as_f64().map(Some),
        o if o.as_object().is_some_and(|m| m.len() == 1 && m.contains_key("$num")) => {
            match o.get("$num").and_then(Value::as_str) {
                Some("NaN") => Some(Some(f64::NAN)),
                Some("Infinity") => Some(Some(f64::INFINITY)),
                Some("-Infinity") => Some(Some(f64::NEG_INFINITY)),
                Some("-0") => Some(Some(-0.0)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Plain `String` arg; outer `None` = unrepresentable.
fn req_string(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// f64 → `Value` matching how the recorded corpus serializes JS
/// numbers: integral values become JSON integers (`16000`, not
/// `16000.0`); non-finite becomes the `$num` marker.
fn js_num_value(f: f64) -> Value {
    if f.is_nan() {
        serde_json::json!({"$num": "NaN"})
    } else if f == f64::INFINITY {
        serde_json::json!({"$num": "Infinity"})
    } else if f == f64::NEG_INFINITY {
        serde_json::json!({"$num": "-Infinity"})
    } else if f.fract() == 0.0 && f.abs() < 9_007_199_254_740_992.0 {
        Value::from(f as i64)
    } else {
        Value::from(f)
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
        let a0 = arg(&args, 0);
        let a1 = arg(&args, 1);
        let a2 = arg(&args, 2);

        // Each arm yields Option<Result<Value-or-other, String>>;
        // None = unrepresentable arg → skip.
        let result: Option<Result<Value, String>> = match fn_name {
            "geminiCLIUserAgent" => opt_string(&a0)
                .map(|m| gemini_cli_user_agent(m)),
            "getPlatformEnum" => Some(get_platform_enum()),
            "getPlatformUserAgent" => Some(get_platform_user_agent()),
            "supportsGrokCliReasoningEffort" => Some(supports_grok_cli_reasoning_effort(a0)),
            "resolveDefaultProfileArn" => Some(resolve_default_profile_arn(a0)),
            "normalizeKiroUpstreamModelId" => req_string(&a0)
                .map(|m| normalize_kiro_upstream_model_id(m).map(Value::from)),
            "resolveKiroModelIntent" => Some(resolve_kiro_model_intent(a0)),
            "applyKiroThinkingOverride" => Some(apply_kiro_thinking_override(a0, a1)),
            "resolveKiroThinkingBudget" => match (opt_value(&a1), opt_string(&a2)) {
                (Some(h), Some(m)) => Some(
                    resolve_kiro_thinking_budget(a0, h, m).map(|o| {
                        o.map(js_num_value).unwrap_or(Value::Null)
                    }),
                ),
                _ => None,
            },
            "extractKiroEffortLevel" => Some(extract_kiro_effort_level(a0, a1)),
            "buildKiroAdditionalModelRequestFields" => match opt_string(&a1) {
                Some(p) => Some(build_kiro_additional_model_request_fields(a0, p, a2)),
                None => None,
            },
            "resolveKiroEffortPath" => Some(resolve_kiro_effort_path(a0)),
            "supportsKiroAdditionalModelRequestFields" => {
                Some(supports_kiro_additional_model_request_fields(a0))
            }
            "usesKiroNativeGptEffort" => Some(uses_kiro_native_gpt_effort(a0, a1)),
            "buildKiroAdditionalModelRequestFieldsForModel" => {
                Some(build_kiro_additional_model_request_fields_for_model(a0, a1))
            }
            "isThinkingEnabled" => match (opt_value(&a1), opt_string(&a2)) {
                (Some(h), Some(m)) => Some(is_thinking_enabled(a0, h, m).map(Value::from)),
                _ => None,
            },
            "isAgenticModel" => req_string(&a0)
                .map(|m| is_agentic_model(m).map(Value::from)),
            "stripAgenticSuffix" => req_string(&a0)
                .map(|m| strip_agentic_suffix(m).map(Value::from)),
            "isThinkingModel" => req_string(&a0)
                .map(|m| is_thinking_model(m).map(Value::from)),
            "stripThinkingSuffix" => req_string(&a0)
                .map(|m| strip_thinking_suffix(m).map(Value::from)),
            "resolveKiroModel" => req_string(&a0)
                .map(|m| resolve_kiro_model(m)),
            "buildThinkingSystemPrefix" => opt_f64(&a0)
                .map(|b| build_thinking_system_prefix(b)),
            "getModelInfo" => Some(get_model_info(a0)),
            "resolveOllamaLocalHost" => Some(resolve_ollama_local_host(a0)),
            "resolveXiaomiTokenplanBaseUrl" => Some(resolve_xiaomi_tokenplan_base_url(a0)),
            "resolveRetryEntry" => Some(resolve_retry_entry(a0)),
            "getTtsVoicesForModel" => Some(get_tts_voices_for_model(a0, a1)),
            "buildTtsProviderModels" => Some(build_tts_provider_models()),
            _ => {
                skipped += 1;
                continue;
            }
        };

        let Some(result) = result else {
            skipped += 1;
            continue;
        };
        replayed += 1;

        match (result, case.get("ok"), case.get("error")) {
            (Ok(g), Some(expected), _) => {
                if &g != expected {
                    mismatches.push(format!("{case}\n  got {g}, want {expected}"));
                }
            }
            (Err(e), _, Some(Value::String(ee))) => {
                if &e != ee {
                    mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
                }
            }
            (Ok(g), None, Some(_)) => {
                mismatches.push(format!("{case}\n  got Ok({g}), want error"));
            }
            (Err(e), Some(_), None) => {
                mismatches.push(format!("{case}\n  got Err({e}), want ok"));
            }
            _ => {}
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped={skipped} mismatches={}",
        mismatches.len()
    );
    for m in mismatches.iter().take(30) {
        eprintln!("{m}");
    }
    assert!(mismatches.is_empty(), "{} mismatches", mismatches.len());
}
