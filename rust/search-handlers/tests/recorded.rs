//! Replay the rust-anything recorded corpus (`cases.jsonl`, 630 cases
//! generated against the JS original) through the typed API.
//!
//! - `parseDomainFilter`: `args[0]` is a string array, `$undefined`, or
//!   absent → `Option<Vec<String>>`; result compared field-wise.
//! - `toPageNumber`: `offset`/`maxResults` decode `$undefined` → `None`
//!   and `{"$num": …}` → the exact `f64` (`NaN`, `±Infinity`, `-0.0`
//!   are all representable); `ok` decodes the same way (`None` ≡
//!   `{"$undefined":true}`). `NaN` compares NaN-aware.
//! - `normalizeSearchResponse`: args pass through verbatim — `port::`
//!   is the JS-semantics engine and honors wire markers exactly, so
//!   marker args replay with full fidelity; `ok` compares as `Value`.

use search_handlers::{normalize_search_response, parse_domain_filter, to_page_number};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn is_undefined(v: &Value) -> bool {
    marker(v, "$undefined") == Some(&Value::Bool(true))
}

/// Decode a recorded JS number-or-undefined into `Option<f64>`.
/// `{"$num": "NaN"|"Infinity"|"-Infinity"|"-0"|…}` and plain JSON
/// numbers both map; `{"$undefined":true}`/absent → `None`.
fn js_num(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    if is_undefined(v) {
        return None;
    }
    if let Some(n) = v.as_f64() {
        return Some(n);
    }
    let raw = marker(v, "$num")?.as_str()?;
    Some(match raw {
        "NaN" => f64::NAN,
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "-0" => -0.0,
        s => s.parse::<f64>().ok()?,
    })
}

/// `ok` side of `toPageNumber`: `{"$undefined":true}` → `None`,
/// `{"$num": …}`/number → `Some(f64)`.
fn expected_page(v: Option<&Value>) -> Option<Option<f64>> {
    let v = v?;
    if is_undefined(v) {
        return Some(None);
    }
    js_num(Some(v)).map(Some)
}

fn num_eq(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

fn opt_num_eq(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => num_eq(x, y),
        _ => false,
    }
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
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let expected = case.get("ok").cloned();

        match fname {
            "parseDomainFilter" => {
                let arg = args.first();
                let input: Option<Vec<String>> = match arg {
                    None => None,
                    Some(v) if is_undefined(v) => None,
                    Some(Value::Array(items)) => {
                        let mut out = Vec::with_capacity(items.len());
                        let mut bad = false;
                        for it in items {
                            match it.as_str() {
                                Some(s) => out.push(s.to_string()),
                                None => {
                                    bad = true;
                                    break;
                                }
                            }
                        }
                        if bad {
                            skipped += 1;
                            continue;
                        }
                        Some(out)
                    }
                    // Non-array, non-undefined `domainFilter` is
                    // unrepresentable in `Option<Vec<String>>`.
                    Some(_) => {
                        skipped += 1;
                        continue;
                    }
                };
                ran += 1;
                match parse_domain_filter(input) {
                    Ok(f) => {
                        let exp_inc = expected
                            .as_ref()
                            .and_then(|e| e.get("includes"))
                            .and_then(Value::as_array);
                        let exp_exc = expected
                            .as_ref()
                            .and_then(|e| e.get("excludes"))
                            .and_then(Value::as_array);
                        let inc_ok = exp_inc.is_some_and(|a| {
                            a.len() == f.includes.len()
                                && a.iter()
                                    .zip(&f.includes)
                                    .all(|(x, y)| x.as_str() == Some(y.as_str()))
                        });
                        let exc_ok = exp_exc.is_some_and(|a| {
                            a.len() == f.excludes.len()
                                && a.iter()
                                    .zip(&f.excludes)
                                    .all(|(x, y)| x.as_str() == Some(y.as_str()))
                        });
                        if !(inc_ok && exc_ok) {
                            mismatches.push(format!(
                                "parseDomainFilter({arg:?}): expected {expected:?}, got {f:?}"
                            ));
                        }
                    }
                    Err(e) => mismatches.push(format!(
                        "parseDomainFilter({arg:?}): Err({e})"
                    )),
                }
            }
            "toPageNumber" => {
                let offset = js_num(args.first());
                let max_results = match js_num(args.get(1)) {
                    Some(m) => m,
                    // `maxResults` is a required f64 in JS; a missing or
                    // non-numeric recorded arg cannot be expressed — skip.
                    None => {
                        skipped += 1;
                        continue;
                    }
                };
                let Some(expected_page) = expected_page(expected.as_ref()) else {
                    skipped += 1;
                    continue;
                };
                ran += 1;
                match to_page_number(offset, max_results) {
                    Ok(actual) => {
                        if !opt_num_eq(actual, expected_page) {
                            mismatches.push(format!(
                                "toPageNumber({offset:?}, {max_results}): expected {expected_page:?}, got {actual:?}"
                            ));
                        }
                    }
                    Err(e) => mismatches.push(format!(
                        "toPageNumber({offset:?}, {max_results}): Err({e})"
                    )),
                }
            }
            "normalizeSearchResponse" => {
                if args.len() < 4 {
                    skipped += 1;
                    continue;
                }
                ran += 1;
                match normalize_search_response(&args[0], &args[1], &args[2], &args[3]) {
                    Ok(actual) => {
                        if Some(&actual) != expected.as_ref() {
                            mismatches.push(format!(
                                "normalizeSearchResponse({args:?}): expected {expected:?}, got {actual}"
                            ));
                        }
                    }
                    Err(e) => mismatches.push(format!(
                        "normalizeSearchResponse({args:?}): Err({e})"
                    )),
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 500, "only {ran} recorded cases replayed");
}
