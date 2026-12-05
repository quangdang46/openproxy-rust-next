//! Replay the rust-anything recorded corpus (`cases.jsonl`, 57 cases recorded
//! against the JS original) through the real typed API.
//!
//! The corpus has 56 `getWebLoginConfig` lookups and one
//! `listWebLoginProviders`. Marker-bearing args (`$undefined`, `$num`,
//! `$bigint`, `$date`, `$function`) and non-string scalar/object keys are
//! JS-coercion fuzz: they cannot hit a catalog key and are decoded to `None`
//! (JS `null`) here, so they still replay. The array-key case is decoded to
//! its single string element (`["grok-web"]` → `"grok-web"`, JS
//! `ToString` array join). No cases are skipped.

use serde_json::Value;
use web_login_config::{
    WEB_LOGIN_CONFIGS, get_web_login_config, get_web_login_config_value, list_web_login_providers,
};

const CASES: &str = include_str!("../cases.jsonl");

/// The recorded JS `ToString` coercion of an argument, restricted to the
/// shapes present in the corpus. `None` = JS `undefined`.
fn decode_arg(arg: &Value) -> Option<String> {
    match arg {
        Value::String(s) => Some(s.clone()),
        Value::Array(items) if items.len() == 1 => match &items[0] {
            Value::String(s) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    }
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
        let args = case["args"].as_array().expect("args array");
        let expected = &case["ok"];

        let actual = match case["fn"].as_str().unwrap_or_default() {
            "listWebLoginProviders" => {
                assert!(args.is_empty());
                Value::Array(
                    list_web_login_providers()
                        .into_iter()
                        .map(Value::from)
                        .collect(),
                )
            }
            "getWebLoginConfig" => {
                assert_eq!(args.len(), 1);
                // The Value-level API covers prototype members and returns the
                // recorded `$function` markers verbatim.
                let arg = decode_arg(&args[0]);
                get_web_login_config_value(arg.as_deref().map(Value::from).as_ref())
            }
            other => panic!("unknown recorded export: {other}"),
        };

        if actual == *expected {
            replayed += 1;
        } else {
            mismatches += 1;
            eprintln!(
                "MISMATCH fn={} args={} expected={expected} got={actual}",
                case["fn"], args[0]
            );
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed, 57, "replay corpus must not silently decay");
    assert_eq!(total, 57);
}

#[test]
fn typed_api_matches_catalog_table() {
    assert_eq!(WEB_LOGIN_CONFIGS.len(), 6);
    assert_eq!(
        list_web_login_providers(),
        vec![
            "grok-web",
            "chatgpt-web",
            "gemini-web",
            "muse-web",
            "deepseek-web",
            "uc-web",
        ]
    );
    for (id, cfg) in WEB_LOGIN_CONFIGS.iter() {
        assert_eq!(
            get_web_login_config(Some(*id)).map(|c| c.to_value()),
            Some(cfg.to_value()),
            "{id}"
        );
    }
    assert_eq!(get_web_login_config(None), None);
    assert_eq!(get_web_login_config(Some("constructor")), None);
}
