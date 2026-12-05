//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1429 cases
//! generated against the JS original) through the typed API.
//!
//! Args are fed to `port::*` verbatim: the `js-bridge` helpers natively
//! understand the wire-marker objects (`$undefined`, `$num`, `$utf16`,
//! `$bytes`, ...) that `cases.jsonl` uses to encode non-plain-JSON JS
//! values, and `port` emits the same markers in its `Value` output.
//! Recorded `error` cases assert the typed API returns `Err`.
//! Numbers compare as `f64` (JS has only doubles).

use serde_json::Value;

use provider_capabilities_rs::{
    capabilities_from_service_kind, is_gemini4_model, refine_capabilities, resolve_capabilities,
};

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
    })
}

/// JS `undefined` wire marker for internal port calls.
fn js_undefined() -> Value {
    serde_json::json!({ "$undefined": true })
}

/// JS-value equality: numbers compare as `f64`.
fn js_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            x.as_f64() == y.as_f64()
                || (x.as_f64().is_some_and(|f| f.is_nan())
                    && y.as_f64().is_some_and(|f| f.is_nan()))
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| js_eq(p, q))
        }
        // `{"$function": name}` (the recorder's generic function
        // encoding) and `{"$aliasproto": name}` (the port's precise
        // encoding, revived to `Object.prototype[name]` by index.cjs)
        // are equivalent for inherited Object.prototype members.
        (Value::Object(x), Value::Object(y))
            if x.len() == 1 && y.len() == 1 =>
        {
            let fx = x.get("$function").and_then(Value::as_str);
            let fy = y.get("$function").and_then(Value::as_str);
            let ax = x.get("$aliasproto").and_then(Value::as_str);
            let ay = y.get("$aliasproto").and_then(Value::as_str);
            if fx.is_some() || fy.is_some() || ax.is_some() || ay.is_some() {
                // `Object.prototype.constructor` IS `Object` — the
                // recorder's `$function:"Object"` equals the port's
                // `$aliasproto:"constructor"`.
                let obj_ctor = |f: Option<&str>, a: Option<&str>| {
                    (f == Some("Object") && a == Some("constructor"))
                        || (f == Some("constructor") && a == Some("Object"))
                };
                return (fx.is_some() && fx == fy)
                    || (ax.is_some() && ax == ay)
                    || (fx.is_some() && fx == ay)
                    || (ax.is_some() && ax == fy)
                    || obj_ctor(fx, ay)
                    || obj_ctor(ax, fy);
            }
            x.len() == y.len()
                && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| js_eq(v, w)))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| js_eq(v, w)))
        }
        _ => a == b,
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
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let expected = case.get("ok");
        let is_error_case = case.get("error").is_some();

        let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);

        ran += 1;
        let actual: Result<Value, String> = match f {
            "capabilitiesFromServiceKind" => capabilities_from_service_kind(arg(0)),
            "isGemini4Model" => is_gemini4_model(arg(0)),
            "getCapabilitiesForModel" => {
                // JS composition (index.cjs): resolve -> if the stage is
                // `$caps` return it, else `$refine` + catalog
                // modalities/limits (undefined in the record env).
                match resolve_capabilities(arg(0), arg(1)) {
                    Err(e) => Err(e),
                    Ok(stage) => {
                        if let Some(o) = stage.as_object() {
                            if let Some(caps) = o.get("$caps") {
                                Ok(caps.clone())
                            } else if let Some(r) = o.get("$refine") {
                                let get = |k: &str| r.get(k).cloned().unwrap_or(Value::Null);
                                refine_capabilities(
                                    get("base"), get("provider"), get("model"),
                                    js_undefined(), js_undefined(),
                                )
                            } else {
                                Ok(stage)
                            }
                        } else {
                            Ok(stage)
                        }
                    }
                }
            }
            other => { skipped += 1; ran -= 1; mismatches.push(format!("unknown fn {other:?}")); continue; }
        };

        if is_error_case {
            if actual.is_ok() {
                mismatches.push(format!(
                    "args={args:?}: expected error, got ok {:?}",
                    actual.unwrap()
                ));
            }
        } else {
            match actual {
                Ok(v) => {
                    if !expected.is_some_and(|e| js_eq(e, &v)) {
                        mismatches.push(format!(
                            "args={args:?}: expected {expected:?}, got {v:?}"
                        ));
                    }
                }
                Err(e) => mismatches.push(format!(
                    "args={args:?}: expected ok {expected:?}, got error {e:?}"
                )),
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
}
