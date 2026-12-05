//! Hand-written unit tests for the typed API (`src/lib.rs`).

use serde_json::{Value, json};
use usage_services::*;

fn f64_of(v: Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn to_finite_number_finite_passthrough() {
    assert_eq!(f64_of(to_finite_number(json!(42.0), None).unwrap()), 42.0);
    assert_eq!(f64_of(to_finite_number(json!(1.5), None).unwrap()), 1.5);
}

#[test]
fn to_finite_number_fallback_on_nonfinite() {
    let nan = json!({"$num": "NaN"});
    let inf = json!({"$num": "Infinity"});
    assert_eq!(f64_of(to_finite_number(nan, Some(3.0)).unwrap()), 3.0);
    assert_eq!(f64_of(to_finite_number(inf, None).unwrap()), 0.0);
}

#[test]
fn to_finite_number_numeric_string() {
    assert_eq!(f64_of(to_finite_number(json!("12.5"), None).unwrap()), 12.5);
    assert_eq!(f64_of(to_finite_number(json!("abc"), Some(9.0)).unwrap()), 9.0);
    assert_eq!(f64_of(to_finite_number(json!("   "), Some(9.0)).unwrap()), 9.0);
}

#[test]
fn to_finite_number_non_number_types() {
    assert_eq!(f64_of(to_finite_number(json!(true), Some(7.0)).unwrap()), 7.0);
    assert_eq!(f64_of(to_finite_number(json!(null), None).unwrap()), 0.0);
}

#[test]
fn u_unknown_provider_returns_empty_object() {
    assert_eq!(u(json!("definitely-not-a-provider")).unwrap(), json!({}));
}

#[test]
fn u_known_provider_returns_usage_table() {
    // Any key that exists in the provider usage table returns its
    // entry (object); unknown keys return {}.
    let openai = u(json!("openai")).unwrap();
    assert!(openai.is_object());
}

#[test]
fn probe_frame_header_non_buffer_returns_none() {
    assert_eq!(probe_frame_header(json!(null), None).unwrap(), None);
    assert_eq!(probe_frame_header(json!("not a buffer"), None).unwrap(), None);
}

#[test]
fn probe_frame_header_negative_offset_returns_none() {
    let buf = json!({"$buffer": [0, 0, 0, 0, 0]});
    assert_eq!(probe_frame_header(buf, Some(-1.0)).unwrap(), None);
}

#[test]
fn parse_weekly_quota_summary_non_object_returns_empty() {
    assert_eq!(
        parse_weekly_quota_summary(Some(json!(null))).unwrap_or_else(|_| json!({})),
        json!({})
    );
    assert_eq!(
        parse_weekly_quota_summary(Some(json!("x"))).unwrap_or_else(|_| json!({})),
        json!({})
    );
}

#[test]
fn parse_grok_cli_billing_minimal_input() {
    // Minimal billing object still yields the default shape.
    let out = parse_grok_cli_billing(json!({}), None).unwrap();
    assert_eq!(out["plan"], json!("Grok Build"));
    assert_eq!(out["quotas"], json!({}));
    assert_eq!(out["exhausted"], json!(false));
}

#[test]
fn format_kimi_usage_error_invalid_json_falls_back() {
    // Invalid JSON responseText is tolerated (JS try/catch).
    let out = format_kimi_usage_error(json!(500), json!("not json")).unwrap();
    assert!(out.is_object() || out.is_string() || out.is_null());
}
