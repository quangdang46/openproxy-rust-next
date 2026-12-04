//! Replay the rust-anything recorded corpus (`cases.jsonl`, 2296 cases
//! generated against the JS original) through the typed API.
//!
//! `Value` args replay verbatim (wire markers understood). `String`
//! args replay only for JSON strings; `Vec<String>` requires a JSON
//! array of strings; `Option<Vec<Value>>` maps array→`Some`,
//! `$undefined`/`null`/missing→`None`; `Option<Value>` maps
//! `null`→`None`, else `Some` (markers included — matching
//! `js::from_json::<Option<Value>>`). Unrepresentable args skip the
//! case. `error` records assert `Err` with the exact `err.message`.

use serde_json::Value;
use shared_utils::*;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

/// Missing args replay as JS `undefined` (the `$undefined` marker) —
/// default parameters and `?.` see `undefined`, not `null`.
fn arg(args: &[Value], i: usize) -> Value {
    args.get(i)
        .cloned()
        .unwrap_or_else(|| serde_json::json!({"$undefined": true}))
}

fn req_string(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

/// `Vec<String>` coercion; outer `None` = unrepresentable.
fn req_string_vec(v: &Value) -> Option<Vec<String>> {
    v.as_array()?
        .iter()
        .map(|x| x.as_str().map(str::to_string))
        .collect()
}

/// `Option<Value>` coercion (planBulkAdd existingNames).
fn opt_value(v: &Value) -> Option<Option<Value>> {
    match v {
        Value::Null => Some(None),
        o if is_undef(o) => Some(Some(o.clone())),
        other => Some(Some(other.clone())),
    }
}

#[test]
fn recorded_cases_replay() {
    // Recorded with API_KEY_SECRET unset → the JS fallback secret.
    unsafe { std::env::remove_var("API_KEY_SECRET") };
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

        // String-returning fns mapped through Value for uniform compare.
        let result: Option<Result<Value, String>> = match fn_name {
            "parseApiKey" => req_string(&a0)
                .map(|m| parse_api_key(m).map(|o| o.unwrap_or(Value::Null))),
            "verifyApiKeyCrc" => req_string(&a0)
                .map(|m| verify_api_key_crc(m).map(Value::from)),
            "isNewFormatKey" => req_string(&a0)
                .map(|m| is_new_format_key(m).map(Value::from)),
            "getErrorCode" => req_string(&a0)
                .map(|m| get_error_code(m).map(|o| o.map(Value::from).unwrap_or(Value::Null))),
            "planBulkAdd" => match (req_string_vec(&a0), opt_value(&a1)) {
                (Some(lines), Some(names)) => Some(
                    plan_bulk_add(lines, names, a2).map(Value::from),
                ),
                _ => None,
            },
            // `cn(...classes)` is variadic: the whole args array is the
            // class list (each element stringified, falsy filtered).
            "cn" => Some(cn(Some(args.clone()))),
            "getStatusVariant" => Some(get_status_variant(a0, a1)),
            "getDeactivatedProviderIds" => Some(get_deactivated_provider_ids(a0)),
            "normalizeAllowList" => Some(normalize_allow_list(a0)),
            "keyAccessFromColumns" => Some(key_access_from_columns(a0, a1)),
            "keyAccessToColumns" => Some(key_access_to_columns(a0)),
            "validateKeyAccessInput" => Some(validate_key_access_input(a0)),
            "applyQoderModelNames" => Some(apply_qoder_model_names(a0, a1, a2)),
            "getProviderCustomModelRows" => Some(get_provider_custom_model_rows(a0)),
            "filterProxyPools" => Some(filter_proxy_pools(a0, a1)),
            "getVisibleProxyPoolSelection" => {
                Some(get_visible_proxy_pool_selection(a0, a1))
            }
            "updateProxyPoolSelection" => {
                Some(update_proxy_pool_selection(a0, a1, a2))
            }
            "collectModelValues" => Some(collect_model_values(a0)),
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
