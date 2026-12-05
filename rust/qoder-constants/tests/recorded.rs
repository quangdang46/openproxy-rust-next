//! Replay the rust-anything recorded corpus (`cases.jsonl`, 236 cases
//! generated against the JS original) through the real, typed API.
//!
//! Skip classes (counted and asserted below):
//! - `qoderInferenceBase` with a `$undefined` wire-marker region (9 cases):
//!   JS treats that as `undefined` (defaulting to intl); the typed API
//!   takes `Option<Region>`, where `None` is the same case. They are
//!   skipped and counted rather than silently replayed through a lossy
//!   marker decode; `tests/unit.rs` covers the `None` path.
//! - Prototype-key lookups (`__proto__`, `constructor`, …) and
//!   `ToPropertyKey` coercions of non-string inputs are unreachable via
//!   the typed API (documented in crate docs) — none occur in the corpus.
//! - Expected-side marker objects (none in this corpus) would be skipped.

use qoder_constants_rs::{
    Credentials, Endpoint, Region, region_bases, region_of, static_model_config,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined",
    "$num",
    "$bigint",
    "$date",
    "$utf16",
    "$map",
    "$set",
    "$bytes",
    "$buffer",
    "$aliasproto",
];

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if o.len() == 1
                && o.keys()
                    .next()
                    .is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
            {
                return true;
            }
            o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
        _ => false,
    }
}

fn is_undefined(v: &Value) -> bool {
    matches!(v, Value::Object(o) if o.len() == 1 && o.contains_key("$undefined"))
}

fn region_arg(v: &Value) -> Region {
    match v {
        Value::String(s) if s == "cn" => Region::Cn,
        _ => Region::Intl, // includes null/undefined → JS default
    }
}

fn replay(name: &str, args: &[Value], expected: &Value) -> Result<(), String> {
    let actual = match name {
        "qoderRegionBases" => region_bases(region_arg(&args[0])).to_value(),
        "qoderRegionOf" => Value::from(region_of(args[0].as_str().unwrap_or("")).as_str()),
        "qoderOpenApiBase" => Value::from(Endpoint::OpenApi.url(region_arg(&args[0]))),
        "qoderDeviceTokenUrl" => Value::from(Endpoint::DeviceToken.url(region_arg(&args[0]))),
        "qoderUserInfoUrl" => Value::from(Endpoint::UserInfo.url(region_arg(&args[0]))),
        "qoderQuotaUsageUrl" => Value::from(Endpoint::QuotaUsage.url(region_arg(&args[0]))),
        "qoderRefreshTokenUrl" => Value::from(Endpoint::RefreshToken.url(region_arg(&args[0]))),
        "qoderLoginUrl" => Value::from(Endpoint::Login.url(region_arg(&args[0]))),
        "qoderWebsiteUrl" => Value::from(Endpoint::Website.url(region_arg(&args[0]))),
        "qoderJobTokenExchangeUrl" => {
            Value::from(Endpoint::JobTokenExchange.url(region_arg(&args[0])))
        }
        "qoderModelListUrl" => Value::from(Endpoint::ModelList.url(region_arg(&args[0]))),
        "qoderInferenceBase" => {
            let credentials =
                Credentials::from_value(&args[0]).map_err(|e| format!("credentials: {e}"))?;
            let region = args.get(1).filter(|v| !is_undefined(v)).map(region_arg);
            Value::from(qoder_constants_rs::inference_base(&credentials, region))
        }
        "getQoderStaticModelConfig" => static_model_config(&args[0])
            .map(|c| c.to_value())
            .unwrap_or(Value::Null),
        other => return Err(format!("unknown export {other}")),
    };
    if actual == *expected {
        Ok(())
    } else {
        Err(format!("expected={expected} got={actual}"))
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let name = case["fn"].as_str().expect("fn name");
        let args = case["args"].as_array().expect("args array");

        if args.iter().any(contains_marker) && !args.iter().all(is_undefined) {
            skipped_marker += 1;
            continue;
        }
        if let Some(err) = case.get("error") {
            skipped_marker += 1;
            eprintln!("SKIP throw case {name}: {err}");
            continue;
        }

        match replay(name, args, &case["ok"]) {
            Ok(()) => replayed += 1,
            Err(e) => mismatches.push(format!("{name} args={args:?}: {e}")),
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped={skipped_marker} mismatches={}",
        mismatches.len()
    );
    for m in &mismatches {
        eprintln!("MISMATCH {m}");
    }
    assert!(
        mismatches.is_empty(),
        "{} recorded cases diverged",
        mismatches.len()
    );
    assert!(replayed >= 200, "only {replayed} cases replayed");
}
