//! Replay the rust-anything `cases.jsonl` oracle corpus through the typed
//! API. Cases needing JS-only coercions (wire markers, string/BigInt
//! arguments whose `+`/`-` semantics differ from `ToNumber`, non-array
//! iterables) are skipped and counted — see src/lib.rs "Documented
//! divergences".
//!
//! Pinned clock: `pinned.json` `now_ms = 1_700_000_000_000`; the recorded
//! cases omit the trailing `now` argument the JS adapter injects.

use account_fallback_rs::*;
use serde_json::Value;

const NOW_MS: f64 = 1_700_000_000_000.0;

fn is_marker(v: &Value, key: &str) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key(key))
}

fn is_undef_marker(v: &Value) -> bool {
    is_marker(v, "$undefined")
}

fn num_marker(v: &Value) -> Option<f64> {
    let s = v.as_object()?.get("$num")?.as_str()?;
    Some(match s {
        "NaN" => f64::NAN,
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "-0" => -0.0,
        _ => s.parse::<f64>().ok()?,
    })
}

/// Any single-key `$…` wire marker anywhere in the value.
fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(contains_marker)
        }
        Value::Array(items) => items.iter().any(contains_marker),
        _ => false,
    }
}

/// Decode a numeric argument. Returns `None` to skip the case.
/// Strings/arrays are skipped for `+`-sensitive positions (JS `+` on a
/// string concatenates); plain bool/null/object go through [`to_number`].
fn num_arg(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    if is_undef_marker(v) {
        return None; // caller decides the JS default
    }
    if let Some(n) = num_marker(v) {
        return Some(n);
    }
    if contains_marker(v) {
        return None;
    }
    match v {
        Value::String(_) | Value::Array(_) => None, // `+` concat divergence
        _ => Some(to_number(v)),
    }
}

/// Decode a `+`-safe numeric argument (subtraction/ToNumber contexts).
fn num_arg_sub(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    if is_undef_marker(v) {
        return None;
    }
    if let Some(n) = num_marker(v) {
        return Some(n);
    }
    if contains_marker(v) {
        return None;
    }
    Some(to_number(v))
}

/// Decode a `Timestamp` argument for the `new Date(x)` paths.
fn ts_arg(v: Option<&Value>) -> Result<Option<Timestamp>, ()> {
    match v {
        None => Ok(None),
        Some(v) if is_undef_marker(v) || v.is_null() => Ok(None),
        // "" is JS-falsy → behaves as absent.
        Some(Value::String(s)) if s.is_empty() => Ok(None),
        Some(Value::String(s)) => Ok(Some(Timestamp::Iso(s.clone()))),
        Some(Value::Number(n)) => Ok(Some(Timestamp::EpochMs(n.as_f64().ok_or(())?))),
        Some(v) if let Some(n) = num_marker(v) => Ok(Some(Timestamp::EpochMs(n))),
        Some(Value::Bool(false)) => Ok(None),
        Some(_) => Err(()), // bool true / array / object / $date / $utf16
    }
}

/// Decode an account-record argument (`&Value`).
fn val_arg<'a>(v: Option<&'a Value>) -> Result<&'a Value, ()> {
    match v {
        Some(v) if !contains_marker(v) => Ok(v),
        _ => Err(()),
    }
}

/// Decode an accounts-array argument.
fn accounts_arg<'a>(v: Option<&'a Value>) -> Result<&'a [Value], ()> {
    match v {
        Some(v @ Value::Array(items)) if !contains_marker(v) => Ok(items),
        _ => Err(()),
    }
}

/// errorText decode: string → text; JS-falsy/absent → `""`; other
/// truthy non-strings (JSON.stringify'd in JS) → skip.
fn error_text_arg(v: Option<&Value>) -> Result<String, ()> {
    match v {
        None => Ok(String::new()),
        Some(v) if is_undef_marker(v) => Ok(String::new()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(v) if !json_truthy(v) => Ok(String::new()),
        _ => Err(()),
    }
}

/// provider decode: any string → `Some`; everything else behaves like
/// `null` in JS (`===` against rule providers fails either way).
fn provider_arg(v: Option<&Value>) -> Result<Option<String>, ()> {
    match v {
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(v) if contains_marker(v) => Err(()),
        _ => Ok(None),
    }
}

fn f64_eq(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

#[test]
fn replay_cases() {
    let corpus = include_str!("../cases.jsonl");
    let (mut total, mut replayed, mut skipped) = (0usize, 0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();

    for line in corpus.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).unwrap();
        let fn_name = case["fn"].as_str().unwrap();
        let args = case["args"].as_array().unwrap();
        let arg = |i: usize| args.get(i);
        let has_error = case.get("error").is_some();

        // Result of running the typed API: Ok(Value-ish) or Err(msg).
        // We compare against `ok` (JSON) or `error` (bare message).
        enum Out {
            V(Value),
            B(bool),
            S(Option<String>),
            F(f64),
            Pair(String, String),
            Err(String),
        }

        let out: Result<Out, ()> = (|| {
            match fn_name {
                "getQuotaCooldown" => {
                    // `backoffLevel - 1`: subtraction → ToNumber coercible.
                    let level = match arg(0) {
                        None => 0.0,
                        Some(v) if is_undef_marker(v) => 0.0,
                        Some(v) => num_arg_sub(Some(v)).ok_or(())?,
                    };
                    Ok(Out::F(quota_cooldown(level)))
                }
                "checkFallbackError" => {
                    let status = match arg(0) {
                        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
                        Some(v) if let Some(n) = num_marker(v) => n,
                        Some(v) if is_undef_marker(v) => f64::NAN,
                        Some(v) if !matches!(v, Value::String(_) | Value::Array(_))
                            && !contains_marker(v) =>
                        {
                            to_number(v)
                        }
                        _ => return Err(()),
                    };
                    let error_text = error_text_arg(arg(1))?;
                    let backoff = match arg(2) {
                        None => 0.0,
                        Some(v) if is_undef_marker(v) => 0.0,
                        Some(v) => num_arg(Some(v)).ok_or(())?,
                    };
                    let provider = provider_arg(arg(3))?;
                    Ok(Out::V(check_fallback_error(
                        status,
                        &error_text,
                        backoff,
                        provider.as_deref(),
                    )
                    .to_value()))
                }
                "isAccountUnavailable" => {
                    let until = ts_arg(arg(0))?;
                    Ok(Out::B(is_account_unavailable(until.as_ref(), NOW_MS)))
                }
                "getUnavailableUntil" => {
                    let cooldown = num_arg(arg(0)).ok_or(())?;
                    match get_unavailable_until(cooldown, NOW_MS) {
                        Ok(iso) => Ok(Out::V(Value::String(iso))),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "getEarliestRateLimitedUntil" => {
                    let accounts = accounts_arg(arg(0))?;
                    match get_earliest_rate_limited_until(accounts, NOW_MS) {
                        Ok(iso) => Ok(Out::S(iso)),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "formatRetryAfter" => {
                    let until = ts_arg(arg(0))?;
                    Ok(Out::V(Value::String(format_retry_after(
                        until.as_ref(),
                        NOW_MS,
                    ))))
                }
                "getModelLockKey" => {
                    // `String(model)` — decode JS-side, pass &str.
                    let key = match arg(0) {
                        None => None,
                        Some(v) if is_undef_marker(v) || v.is_null() => None,
                        Some(Value::Bool(false)) => None,
                        Some(Value::Bool(true)) => Some("true".to_string()),
                        Some(Value::String(s)) => Some(s.clone()),
                        Some(Value::Number(n)) => {
                            let f = n.as_f64().ok_or(())?;
                            if f == 0.0 || f.is_nan() {
                                None
                            } else {
                                Some(js_bridge::js::number_to_string(f))
                            }
                        }
                        Some(v) if let Some(n) = num_marker(v) => {
                            if n == 0.0 || n.is_nan() {
                                None
                            } else {
                                Some(js_bridge::js::number_to_string(n))
                            }
                        }
                        Some(Value::Object(_)) => Some("[object Object]".to_string()),
                        _ => return Err(()),
                    };
                    Ok(Out::V(Value::String(model_lock_key(key.as_deref()))))
                }
                "isModelLockActive" => {
                    let conn = val_arg(arg(0))?;
                    let model = match arg(1) {
                        None => None,
                        Some(v) if is_undef_marker(v) || v.is_null() => None,
                        Some(Value::Bool(false)) => None,
                        Some(Value::Bool(true)) => Some("true".to_string()),
                        Some(Value::String(s)) => Some(s.clone()),
                        Some(Value::Number(n)) => {
                            let f = n.as_f64().ok_or(())?;
                            if f == 0.0 || f.is_nan() {
                                None
                            } else {
                                Some(js_bridge::js::number_to_string(f))
                            }
                        }
                        Some(v) if let Some(n) = num_marker(v) => {
                            if n == 0.0 || n.is_nan() {
                                None
                            } else {
                                Some(js_bridge::js::number_to_string(n))
                            }
                        }
                        Some(Value::Object(_)) => Some("[object Object]".to_string()),
                        _ => return Err(()),
                    };
                    match is_model_lock_active(conn, model.as_deref(), NOW_MS) {
                        Ok(b) => Ok(Out::B(b)),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "getEarliestModelLockUntil" => {
                    let conn = val_arg(arg(0))?;
                    match get_earliest_model_lock_until(conn, NOW_MS) {
                        Ok(iso) => Ok(Out::S(iso)),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "buildModelLockUpdate" => {
                    let model = match arg(0) {
                        None => None,
                        Some(v) if is_undef_marker(v) || v.is_null() => None,
                        Some(Value::Bool(false)) => None,
                        Some(Value::Bool(true)) => Some("true".to_string()),
                        Some(Value::String(s)) => Some(s.clone()),
                        Some(Value::Number(n)) => {
                            let f = n.as_f64().ok_or(())?;
                            if f == 0.0 || f.is_nan() {
                                None
                            } else {
                                Some(js_bridge::js::number_to_string(f))
                            }
                        }
                        Some(v) if let Some(n) = num_marker(v) => {
                            if n == 0.0 || n.is_nan() {
                                None
                            } else {
                                Some(js_bridge::js::number_to_string(n))
                            }
                        }
                        Some(Value::Object(_)) => Some("[object Object]".to_string()),
                        _ => return Err(()),
                    };
                    let cooldown = num_arg(arg(1)).ok_or(())?;
                    match build_model_lock_update(model.as_deref(), cooldown, NOW_MS) {
                        Ok((k, iso)) => Ok(Out::Pair(k, iso)),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "buildClearModelLocksUpdate" => {
                    let conn = val_arg(arg(0))?;
                    match build_clear_model_locks_update(conn) {
                        Ok(v) => Ok(Out::V(v)),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "filterAvailableAccounts" => {
                    let accounts = accounts_arg(arg(0))?;
                    // excludeId: JS `excludeId && acc.id === excludeId`.
                    let exclude = match arg(1) {
                        Some(v) if contains_marker(v) => return Err(()),
                        Some(v) if !json_truthy(v) || is_undef_marker(v) => None,
                        Some(v) => Some(v.clone()),
                        None => None,
                    };
                    match filter_available_accounts(accounts, exclude.as_ref(), NOW_MS) {
                        Ok(v) => Ok(Out::V(Value::Array(v))),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                "resetAccountState" => {
                    let acc = val_arg(arg(0))?;
                    Ok(Out::V(reset_account_state(acc)))
                }
                "applyErrorState" => {
                    let acc = val_arg(arg(0))?;
                    let status = match arg(1) {
                        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
                        Some(v) if let Some(n) = num_marker(v) => n,
                        Some(v) if is_undef_marker(v) => f64::NAN,
                        Some(v)
                            if !matches!(v, Value::String(_) | Value::Array(_))
                                && !contains_marker(v) =>
                        {
                            to_number(v)
                        }
                        _ => return Err(()),
                    };
                    let error_text = error_text_arg(arg(2))?;
                    match apply_error_state(acc, status, &error_text, NOW_MS) {
                        Ok(v) => Ok(Out::V(v)),
                        Err(e) => Ok(Out::Err(e)),
                    }
                }
                _ => return Err(()),
            }
        })();

        let Ok(out) = out else {
            skipped += 1;
            continue;
        };

        // Compare.
        let pass = if has_error {
            match &out {
                Out::Err(e) => *e == case["error"].as_str().unwrap_or(""),
                _ => false,
            }
        } else {
            let ok = &case["ok"];
            if contains_marker(ok) {
                skipped += 1;
                continue;
            }
            match (&out, ok) {
                (Out::V(v), Value::Bool(b)) => *v == Value::Bool(*b),
                (Out::V(v), _) => *v == *ok,
                (Out::B(b), Value::Bool(e)) => b == e,
                (Out::B(b), _) => {
                    // JS may return non-bool; compare loosely via JSON.
                    *b == ok.as_bool().unwrap_or(false)
                }
                (Out::S(s), Value::Null) => s.is_none(),
                (Out::S(s), Value::String(e)) => s.as_deref() == Some(e.as_str()),
                (Out::S(_), _) => false,
                (Out::F(f), Value::Number(n)) => f64_eq(*f, n.as_f64().unwrap_or(f64::NAN)),
                (Out::Pair(k, iso), Value::Object(o)) => {
                    o.len() == 1 && o.get(k).and_then(Value::as_str) == Some(iso.as_str())
                }
                (Out::Err(_), _) => false,
                _ => false,
            }
        };

        if pass {
            replayed += 1;
        } else {
            failures.push(format!(
                "{} args={}",
                fn_name,
                serde_json::to_string(&args).unwrap_or_default()
            ));
        }
    }

    eprintln!(
        "recorded: total={} replayed={} skipped={} failures={}",
        total,
        replayed,
        skipped,
        failures.len()
    );
    for f in failures.iter().take(20) {
        eprintln!("  FAIL {f}");
    }
    assert!(failures.is_empty(), "{} recorded cases diverged", failures.len());
    // Guard against silent harness decay.
    assert!(replayed > 1000, "replayed too few cases: {replayed}");
}
