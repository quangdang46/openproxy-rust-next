//! Replay the rust-anything recorded corpus (`cases.jsonl`, 357 cases
//! generated against the JS original) through the typed API.
//!
//! - `inspectSSELine` / `scanSSEBuffer`: `line`/`text` must be JS
//!   strings — non-string args are the recorded `trimStart`/`split`
//!   TypeErrors, unrepresentable in `&str` (skipped + counted).
//! - `scanSSEBuffer` `state` (arg 2): absent/`undefined` → default;
//!   a plain object → `SseScanState` built from `sawContent`/
//!   `finishReason` (extra JS keys are dropped by the typed state —
//!   comparison covers only the three state fields). Arrays,
//!   primitives, wire markers, and non-boolean `sawContent` are
//!   skipped.
//! - `isNoRetryFinish`: falsy args → `None`; truthy args are coerced
//!   with JS `String(v)` semantics (arrays `,`-join, objects
//!   `"[object Object]"`, numbers via V8-exact `number_to_string`) so
//!   every recorded arg shape replays.
//! - `deltaHasClientContent`: any plain-JSON arg → `Some(&Value)`;
//!   wire markers anywhere skip the case.
//! - Expected values containing wire markers skip the case.

use emptyfailover_rs::{
    SseScanState, delta_has_client_content, inspect_sse_line, is_no_retry_finish,
};
use serde_json::{Value, json};

const CASES: &str = include_str!("../cases.jsonl");

const MARKER_KEYS: &[&str] = &[
    "$undefined", "$num", "$bigint", "$date", "$utf16", "$map", "$set", "$bytes", "$buffer",
    "$aliasproto",
];

fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| MARKER_KEYS.contains(&k.as_str()))
    })
}

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            if is_marker(v) {
                return true;
            }
            o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
        _ => false,
    }
}

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// JS truthiness for plain JSON (`undefined` handled by callers).
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `String(v)` for plain JSON (markers handled by callers).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// `state` arg → `Option<SseScanState>`: `None` = skip the case.
fn scan_state_arg(v: Option<&Value>) -> Option<SseScanState> {
    match v {
        // absent / undefined marker → JS default parameter.
        None => Some(SseScanState::new()),
        Some(v) if is_undef_marker(v) => Some(SseScanState::new()),
        Some(val @ Value::Object(o)) => {
            if contains_marker(val) {
                return None;
            }
            // `sawContent` must be absent or a real boolean — the typed
            // state is `bool` and JS truthy-non-bool values diverge.
            match o.get("sawContent") {
                None | Some(Value::Bool(_)) => {}
                _ => return None,
            }
            Some(SseScanState {
                saw_content: matches!(o.get("sawContent"), Some(Value::Bool(true))),
                finish_reason: o.get("finishReason").cloned().filter(|f| !f.is_null()),
                pending: String::new(),
            })
        }
        _ => None,
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_nonstring = 0usize;
    let mut skipped_marker = 0usize;
    let mut skipped_state = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().unwrap();
        let args = case["args"].as_array().expect("args array");
        let expected = &case["ok"];
        let is_error_case = case.get("error").is_some();

        match f {
            "deltaHasClientContent" => {
                let arg = args.first();
                if let Some(a) = arg
                    && contains_marker(a)
                {
                    skipped_marker += 1;
                    continue;
                }
                replayed += 1;
                let actual = delta_has_client_content(arg);
                let expected_bool = if is_error_case {
                    // deltaHasClientContent never throws for plain args.
                    mismatches += 1;
                    eprintln!("MISMATCH expected error: args={args:?}");
                    continue;
                } else {
                    expected.as_bool().expect("bool result")
                };
                if actual != expected_bool {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} expected={expected_bool} got={actual}");
                }
            }
            "inspectSSELine" => {
                let Some(Value::String(s)) = args.first() else {
                    skipped_nonstring += 1;
                    continue;
                };
                if is_error_case {
                    // String args only error on non-iterable `choices`
                    // (a marker-free plain-JSON case — replayable).
                }
                replayed += 1;
                let actual = inspect_sse_line(s);
                if is_error_case {
                    if actual.is_ok() {
                        mismatches += 1;
                        eprintln!("MISMATCH expected error, got ok: args={args:?}");
                    }
                    continue;
                }
                let Ok(info) = actual else {
                    mismatches += 1;
                    eprintln!("MISMATCH expected ok, got err: args={args:?}");
                    continue;
                };
                if contains_marker(expected) {
                    skipped_marker += 1;
                    replayed -= 1;
                    continue;
                }
                if info.to_value() != *expected {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH {f} arg={s:?}\n  expected={expected}\n  got={}",
                        info.to_value()
                    );
                }
            }
            "scanSSEBuffer" => {
                let Some(Value::String(text)) = args.first() else {
                    skipped_nonstring += 1;
                    continue;
                };
                // A `Value::String` cannot contain wire markers.
                let Some(mut state) = scan_state_arg(args.get(1)) else {
                    skipped_state += 1;
                    continue;
                };
                replayed += 1;
                if is_error_case {
                    // `state.pending = …` on a typed state can't throw;
                    // inspect errors still propagate.
                    if state.scan(text).is_ok() {
                        mismatches += 1;
                        eprintln!("MISMATCH expected error, got ok: args={args:?}");
                    }
                    continue;
                }
                if contains_marker(expected) {
                    skipped_marker += 1;
                    replayed -= 1;
                    continue;
                }
                if let Err(e) = state.scan(text) {
                    mismatches += 1;
                    eprintln!("MISMATCH expected ok, got err {e}: args={args:?}");
                    continue;
                }
                // Compare the three typed state fields against the
                // expected (possibly key-extended) state object. JS
                // only inserts `sawContent`/`finishReason` keys when it
                // writes them — an absent key means "never set".
                let exp = expected.as_object().expect("state object");
                let got_fin = state.finish_reason.clone().unwrap_or(Value::Null);
                let saw_ok = match exp.get("sawContent") {
                    None => !state.saw_content,
                    Some(v) => *v == json!(state.saw_content),
                };
                let fin_ok = match exp.get("finishReason") {
                    None => state.finish_reason.is_none(),
                    Some(v) => *v == got_fin,
                };
                let pend_ok = exp.get("pending") == Some(&json!(state.pending));
                let ok = saw_ok && fin_ok && pend_ok;
                if !ok {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH {f} args={args:?}\n  expected={expected}\n  \
                         got saw={} fin={} pend={:?}",
                        state.saw_content, got_fin, state.pending
                    );
                }
            }
            "isNoRetryFinish" => {
                let arg = args.first();
                // Falsy → `None`; truthy → JS `String(v)` coercion.
                let coerced = match arg {
                    None => None,
                    Some(Value::Null) => None,
                    Some(v) if !truthy(v) => None,
                    Some(v) => {
                        if contains_marker(v) {
                            skipped_marker += 1;
                            continue;
                        }
                        Some(js_to_string(v))
                    }
                };
                replayed += 1;
                let actual = is_no_retry_finish(coerced.as_deref());
                let expected_bool = if is_error_case {
                    mismatches += 1;
                    eprintln!("MISMATCH expected error: args={args:?}");
                    continue;
                } else {
                    expected.as_bool().expect("bool result")
                };
                if actual != expected_bool {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} expected={expected_bool} got={actual}");
                }
            }
            other => panic!("unexpected fn {other}"),
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_nonstring={skipped_nonstring} \
         skipped_marker={skipped_marker} skipped_state={skipped_state} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert!(replayed >= 150, "only {replayed} cases replayed");
}
