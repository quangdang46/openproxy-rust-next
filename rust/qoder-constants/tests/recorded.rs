//! Replay the rust-anything recorded corpus (`cases.jsonl`, 248 cases
//! generated against the JS original) through the typed API.
//!
//! The corpus exercises the 12 standard fuzz arguments per export.
//! The only marker-bearing args are `{"$undefined":true}` passed as the
//! `region` argument of `qoderInferenceBase` — JS `undefined` triggers
//! the `region = QODER_REGION_INTL` default, which the typed API
//! models as `None`; every other marker-shaped object would be an
//! ordinary object anyway and lands on the same `intl` fallback, so no
//! case needs skipping.

use qoder_constants_rs::{
    get_qoder_static_model_config, qoder_device_token_url, qoder_inference_base,
    qoder_job_token_exchange_url, qoder_login_url, qoder_model_list_url, qoder_open_api_base,
    qoder_quota_usage_url, qoder_refresh_token_url, qoder_region_bases, qoder_region_of,
    qoder_user_info_url, qoder_website_url,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// `Option` results: `None` is JS `undefined` → the wire marker.
fn opt_value(o: Option<Value>) -> Value {
    o.unwrap_or_else(|| serde_json::json!({ "$undefined": true }))
}

fn opt_str(o: Option<&str>) -> Value {
    opt_value(o.map(|s| Value::String(s.to_string())))
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().expect("fn name");
        let args = case["args"].as_array().expect("args array");
        let expected = &case["ok"];

        replayed += 1;
        let actual = match f {
            "qoderRegionBases" => opt_value(qoder_region_bases(&args[0]).map(|b| b.to_value())),
            "qoderRegionOf" => Value::String(qoder_region_of(&args[0]).as_str().into()),
            "qoderOpenApiBase" => opt_str(qoder_open_api_base(&args[0])),
            "qoderDeviceTokenUrl" => Value::String(qoder_device_token_url(&args[0])),
            "qoderUserInfoUrl" => Value::String(qoder_user_info_url(&args[0])),
            "qoderQuotaUsageUrl" => Value::String(qoder_quota_usage_url(&args[0])),
            "qoderRefreshTokenUrl" => Value::String(qoder_refresh_token_url(&args[0])),
            "qoderLoginUrl" => opt_str(qoder_login_url(&args[0])),
            "qoderWebsiteUrl" => opt_str(qoder_website_url(&args[0])),
            "qoderJobTokenExchangeUrl" => Value::String(qoder_job_token_exchange_url(&args[0])),
            "qoderModelListUrl" => Value::String(qoder_model_list_url(&args[0])),
            "qoderInferenceBase" => {
                // `region = QODER_REGION_INTL` default — absent or
                // `undefined` both take the intl path.
                let region = args.get(1).filter(|a| !is_undef_marker(a));
                let region = region.map(|r| r as &Value);
                match qoder_inference_base(&args[0], region) {
                    Ok(s) => Value::String(s.into()),
                    Err(e) => {
                        mismatches += 1;
                        eprintln!("ERROR args={args:?} fn={f}: {e}");
                        continue;
                    }
                }
            }
            "getQoderStaticModelConfig" => {
                get_qoder_static_model_config(&args[0]).unwrap_or(Value::Null)
            }
            other => panic!("unhandled fn {other}"),
        };

        if actual != *expected {
            mismatches += 1;
            eprintln!("MISMATCH fn={f} args={args:?} expected={expected} got={actual}");
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed, total, "every recorded case should replay");
}
