//! Replay the rust-anything recorded corpus (`cases.jsonl`, 685 cases
//! generated against the JS original) through the typed API.
//!
//! `Value` args replay verbatim (wire markers understood). `Option<Value>`
//! maps `null`→`None`, else `Some` (markers included — matching
//! `js::from_json::<Option<Value>>`). `Option<f64>` maps
//! number/`$num`→`Some`, `null`/`$undefined`/missing→`None`. Missing
//! args replay as the `$undefined` marker. Unrepresentable args skip
//! the case. `error` records assert `Err` with the exact `err.message`.

use serde_json::Value;
use usage_services::*;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

/// Missing args replay as JS `undefined` (the `$undefined` marker).
fn arg(args: &[Value], i: usize) -> Value {
    args.get(i)
        .cloned()
        .unwrap_or_else(|| serde_json::json!({"$undefined": true}))
}

/// `Option<Value>` coercion: `null` → `None`, else `Some`.
fn opt_value(v: &Value) -> Option<Option<Value>> {
    match v {
        Value::Null => Some(None),
        other => Some(Some(other.clone())),
    }
}

/// `Option<f64>` coercion.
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

        let result: Option<Result<Value, String>> = match fn_name {
            "parseWeeklyQuotaSummary" => opt_value(&a0).map(|d| parse_weekly_quota_summary(d)),
            "parseClaudeResetGrants" => Some(parse_claude_reset_grants(a0)),
            "parseGlmQuotaResponse" => Some(parse_glm_quota_response(a0)),
            "parseGrokCliBilling" => opt_value(&a1)
                .map(|u| parse_grok_cli_billing(a0, u)),
            "probeFrameHeader" => opt_f64(&a1).map(|o| {
                probe_frame_header(a0, o).map(|r| r.unwrap_or(Value::Null))
            }),
            "decodeGrokCreditsFrame" => Some(
                decode_grok_credits_frame(a0).map(|r| r.unwrap_or(Value::Null)),
            ),
            "formatKimiUsageError" => Some(format_kimi_usage_error(a0, a1)),
            "U" => Some(u(a0)),
            "toFiniteNumber" => opt_f64(&a1)
                .map(|f| to_finite_number(a0, f)),
            "normalizeCloudCodeProjectId" => Some(normalize_cloud_code_project_id(a0)),
            "formatZedPlanLabel" => Some(format_zed_plan_label(a0)),
            "parseZedUsageLimit" => Some(parse_zed_usage_limit(a0)),
            "isZedTokenBillingModelRequestsLimit" => {
                Some(is_zed_token_billing_model_requests_limit(a0))
            }
            "parseZedAuthenticatedUserUsage" => Some(parse_zed_authenticated_user_usage(a0)),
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
            // Option<Value>/Option<f64>-returning fns serialize JS
            // null/undefined distinctly — compare via a normalizer.
            (Ok(g), Some(expected), _) => {
                if !values_equal(&g, expected) {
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

/// Value equality tolerant of the corpus's number serialization:
/// `1` vs `1.0`, `null` vs `{"$undefined":true}` where JS `undefined`
/// was recorded as null.
fn values_equal(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Null, Value::Null) => true,
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| values_equal(x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(k, v)| b.get(k).is_some_and(|w| values_equal(v, w)))
        }
        _ => got == want,
    }
}
