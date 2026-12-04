//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1304 cases
//! generated against the JS original) through the typed API.
//!
//! `Value` args replay verbatim (wire markers understood). `String`
//! args replay only for JSON strings; `Option<Value>` maps
//! `null`→`None`, else `Some` (markers included — matching
//! `js::from_json::<Option<Value>>`). Missing args replay as the
//! `$undefined` marker (JS `undefined` → default parameters). Unrepresentable
//! args skip the case. `error` records assert `Err` with the exact
//! `err.message` string.

use serde_json::Value;
use src_lib::*;

const CASES: &str = include_str!("../cases.jsonl");

/// Missing args replay as JS `undefined` (the `$undefined` marker).
fn arg(args: &[Value], i: usize) -> Value {
    args.get(i)
        .cloned()
        .unwrap_or_else(|| serde_json::json!({"$undefined": true}))
}

fn req_string(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// `Option<Value>` coercion: `null` → `None`, else `Some`.
fn opt_value(v: &Value) -> Option<Option<Value>> {
    match v {
        Value::Null => Some(None),
        other => Some(Some(other.clone())),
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
        let a3 = arg(&args, 3);

        let result: Option<Result<Value, String>> = match fn_name {
            "isValidComboPresetName" => req_string(&a0)
                .map(|m| is_valid_combo_preset_name(m).map(Value::from)),
            "isXaiModel" => req_string(&a0)
                .map(|m| is_xai_model(m).map(Value::from)),
            "normalizeProviderSpecificData" => match (opt_value(&a1), opt_value(&a2)) {
                (Some(b), Some(p)) => Some(normalize_provider_specific_data(a0, b, p)),
                _ => None,
            },
            "parseGrokBuildConfig" => Some(parse_grok_build_config(a0)),
            "applyGrokBuildConfig" => Some(apply_grok_build_config(a0, a1)),
            "resetGrokBuildConfig" => Some(reset_grok_build_config(a0)),
            "getGrokSubagentSlot" => Some(get_grok_subagent_slot(a0)),
            "resolveMimoRegionBase" => Some(resolve_mimo_region_base(a0)),
            "originOf" => Some(origin_of(a0)),
            "clearedSessionCookie" => Some(cleared_session_cookie()),
            "encodeSessionCookie" => Some(encode_session_cookie(a0)),
            "decodeSessionCookie" => Some(decode_session_cookie(a0)),
            "sessionFromRequest" => Some(session_from_request(a0)),
            "readSessionIdentity" => Some(read_session_identity(a0)),
            "rewriteMimoBases" => match opt_value(&a3) {
                Some(u) => Some(rewrite_mimo_bases(a0, a1, a2, u)),
                None => None,
            },
            "deRewriteUrl" => match opt_value(&a2) {
                Some(u) => Some(de_rewrite_url(a0, a1, u)),
                None => None,
            },
            "isAccountProxyPath" => Some(is_account_proxy_path(a0)),
            "isMimoTakeoverPath" => Some(is_mimo_takeover_path(a0)),
            "takeoverUpstreamPath" => Some(takeover_upstream_path(a0)),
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
