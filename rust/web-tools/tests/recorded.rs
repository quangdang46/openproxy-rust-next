//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! The typed wrappers forward `serde_json::Value` arguments verbatim to the
//! port engine, so marker objects (`$undefined`, `$num`, `$utf16`, …) keep
//! their JS meaning. Cases are skipped only where the typed signature
//! genuinely cannot express the recorded argument:
//!
//! - `&str` parameters given a non-string JS value.
//! - `Option<&str>` seed arguments given non-string, non-undefined values.
//! - `StripRange` entries whose `start`/`end` are not JS numbers.
//!
//! String results are compared after the same lossy UTF-16 decode the typed
//! API performs, so `$utf16` lone-surrogate expectations compare equal.
//! Recorded `error` cases assert the typed API returns the same message.

use serde_json::Value;
use webtools_rs::{
    Entropy, RequestedToolName, StripRange, ToolCall, ToolCallFunction, build_tool_aware_result,
    get_requested_tool_names, parse_loose_json_object, parse_tool_calls_from_text,
    prepare_tool_messages, resolve_requested_tool_name, serialize_tools_to_prompt, strip_ranges,
    to_arguments_string,
};

const CASES: &str = include_str!("../cases.jsonl");

#[derive(Debug)]
enum Out {
    /// Argument not representable in the typed domain.
    Skip,
    /// Result matches the recording.
    Match,
    /// Result differs from the recording.
    Mismatch(String),
    /// The typed API returned the port's error string.
    PortErr(String),
}

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"))
}

/// Decode a JS string-ish value the way the typed API does (plain string or
/// `$utf16` marker → lossy UTF-16).
fn js_string(v: &Value) -> String {
    js_bridge::js::string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

fn js_num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.len() == 1 => match o.get("$num")?.as_str()? {
            "NaN" => Some(f64::NAN),
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            "-0" => Some(-0.0),
            s => s.parse::<f64>().ok(),
        },
        _ => None,
    }
}

/// `&str` parameter: only real JS strings are representable.
fn arg_str(v: &Value) -> Result<String, Out> {
    if v.is_string() {
        Ok(js_string(v))
    } else {
        Err(Out::Skip)
    }
}

/// `Option<&str>`: absent/null/`$undefined` → None; string → Some; else skip.
fn opt_str_arg(v: Option<&Value>) -> Result<Option<String>, Out> {
    match v {
        None => Ok(None),
        Some(v) if v.is_null() || is_undef(v) => Ok(None),
        Some(v) => arg_str(v).map(Some),
    }
}

/// `Option<&Entropy>` arg: absent/null/`$undefined`/non-object → the empty
/// entropy (JS `entropy?.nonce` reads `undefined` on all of those).
fn entropy_arg(v: Option<&Value>) -> Entropy {
    let Some(o) = v.and_then(Value::as_object) else {
        return Entropy::default();
    };
    if v.is_some_and(|v| v.is_null() || is_undef(v)) {
        return Entropy::default();
    }
    Entropy {
        nonce: o
            .get("nonce")
            .and_then(js_bridge::js::string_units)
            .map(|u| String::from_utf16_lossy(&u)),
        now: o.get("now").and_then(js_num),
    }
}

/// `undefined`/`$undefined` and an absent-or-`null` expectation compare equal
/// (JSON recordings cannot distinguish `undefined` from a missing key).
fn undef_equiv(got: &Value, exp: Option<&Value>) -> bool {
    match exp {
        None | Some(Value::Null) => got.is_null() || is_undef(got),
        Some(e) if is_undef(e) => is_undef(got),
        Some(e) => got == e,
    }
}

fn ranges_arg(v: &Value) -> Result<Vec<StripRange>, Out> {
    let items = v.as_array().ok_or(Out::Skip)?;
    items
        .iter()
        .map(|r| {
            let o = r.as_object().ok_or(Out::Skip)?;
            Ok(StripRange {
                start: o.get("start").and_then(js_num).ok_or(Out::Skip)?,
                end: o.get("end").and_then(js_num).ok_or(Out::Skip)?,
            })
        })
        .collect()
}

fn decode_requested_names(v: &Value) -> Vec<RequestedToolName> {
    v.as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let o = item.as_object()?;
                    Some(RequestedToolName {
                        original: js_string(o.get("original")?),
                        normalized: js_string(o.get("normalized")?),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn decode_tool_call(v: &Value) -> Option<ToolCall> {
    let o = v.as_object()?;
    let f = o.get("function")?.as_object()?;
    Some(ToolCall {
        id: js_string(o.get("id")?),
        kind: js_string(o.get("type")?),
        function: ToolCallFunction {
            name: js_string(f.get("name")?),
            arguments: js_string(f.get("arguments")?),
        },
    })
}

fn decode_tool_calls(v: Option<&Value>) -> Option<Vec<ToolCall>> {
    match v {
        Some(Value::Array(items)) => Some(items.iter().filter_map(decode_tool_call).collect()),
        _ => None,
    }
}

/// Compare a String result against the recorded `ok` (string or marker).
fn cmp_str(got: &str, exp: &Value) -> Out {
    if exp.is_string() || js_bridge::js::string_units(exp).is_some() {
        if got == js_string(exp) {
            Out::Match
        } else {
            Out::Mismatch(format!("expected {exp:?}, got {got:?}"))
        }
    } else {
        Out::Mismatch(format!("expected non-string {exp:?}, got {got:?}"))
    }
}

fn run(fname: &str, args: &[Value], expected: Option<&Value>) -> Out {
    let exp = match expected {
        Some(v) => v,
        None => return Out::Skip,
    };
    match fname {
        "getRequestedToolNames" => {
            let tools = args.first().unwrap_or(&Value::Null);
            let got = get_requested_tool_names(tools);
            match exp.as_array() {
                Some(_) if got == decode_requested_names(exp) => Out::Match,
                Some(items) => Out::Mismatch(format!("expected {items:?}, got {got:?}")),
                None => Out::Mismatch(format!("expected non-array {exp:?}")),
            }
        }
        "resolveRequestedToolName" => {
            let emitted = match arg_str(args.first().unwrap_or(&Value::Null)) {
                Ok(s) => s,
                Err(o) => return o,
            };
            let req = args.get(1).unwrap_or(&Value::Null);
            match resolve_requested_tool_name(&emitted, req) {
                Err(e) => Out::PortErr(e),
                Ok(got) => {
                    let want = if exp.is_null() {
                        None
                    } else {
                        Some(js_string(exp))
                    };
                    if got == want {
                        Out::Match
                    } else {
                        Out::Mismatch(format!("expected {exp:?}, got {got:?}"))
                    }
                }
            }
        }
        "parseLooseJsonObject" => {
            let raw = match arg_str(args.first().unwrap_or(&Value::Null)) {
                Ok(s) => s,
                Err(o) => return o,
            };
            match parse_loose_json_object(&raw) {
                Err(e) => Out::PortErr(e),
                Ok(got) => {
                    let want = if exp.is_null() { None } else { Some(exp.clone()) };
                    if got == want {
                        Out::Match
                    } else {
                        Out::Mismatch(format!("expected {exp:?}, got {got:?}"))
                    }
                }
            }
        }
        "stripRanges" => {
            let text = match arg_str(args.first().unwrap_or(&Value::Null)) {
                Ok(s) => s,
                Err(o) => return o,
            };
            let ranges = match ranges_arg(args.get(1).unwrap_or(&Value::Null)) {
                Ok(r) => r,
                Err(o) => return o,
            };
            match strip_ranges(&text, &ranges) {
                Err(e) => Out::PortErr(e),
                Ok(got) => cmp_str(&got, exp),
            }
        }
        "toArgumentsString" => {
            let v = args.first().unwrap_or(&Value::Null);
            match to_arguments_string(v) {
                Err(e) => Out::PortErr(e),
                Ok(got) => cmp_str(&got, exp),
            }
        }
        "serializeToolsToPrompt" => {
            let tools = args.first().unwrap_or(&Value::Null);
            let ent = entropy_arg(args.get(1));
            match serialize_tools_to_prompt(tools, Some(&ent)) {
                Err(e) => Out::PortErr(e),
                Ok(got) => cmp_str(&got, exp),
            }
        }
        "parseToolCallsFromText" => {
            let text = match arg_str(args.first().unwrap_or(&Value::Null)) {
                Ok(s) => s,
                Err(o) => return o,
            };
            let id_seed = match opt_str_arg(args.get(1)) {
                Ok(s) => s,
                Err(o) => return o,
            };
            let req = args.get(2).unwrap_or(&Value::Null);
            let ent = entropy_arg(args.get(3));
            match parse_tool_calls_from_text(&text, id_seed.as_deref(), req, Some(&ent)) {
                Err(e) => Out::PortErr(e),
                Ok(got) => {
                    let Some(o) = exp.as_object() else {
                        return Out::Mismatch(format!("expected non-object {exp:?}"));
                    };
                    let want_content = js_string(o.get("content").unwrap_or(&Value::Null));
                    if got.content != want_content {
                        return Out::Mismatch(format!(
                            "content expected {want_content:?}, got {:?}",
                            got.content
                        ));
                    }
                    let want_calls = decode_tool_calls(o.get("toolCalls"));
                    if got.tool_calls != want_calls {
                        return Out::Mismatch(format!(
                            "toolCalls expected {:?}, got {:?}",
                            o.get("toolCalls"),
                            got.tool_calls
                        ));
                    }
                    Out::Match
                }
            }
        }
        "prepareToolMessages" => {
            let body = args.first().unwrap_or(&Value::Null);
            let msgs = args.get(1).unwrap_or(&Value::Null);
            let ent = entropy_arg(args.get(2));
            match prepare_tool_messages(body, msgs, Some(&ent)) {
                Err(e) => Out::PortErr(e),
                Ok(got) => {
                    let Some(o) = exp.as_object() else {
                        return Out::Mismatch(format!("expected non-object {exp:?}"));
                    };
                    let want_has = matches!(o.get("hasTools"), Some(Value::Bool(true)));
                    if got.has_tools != want_has {
                        return Out::Mismatch(format!(
                            "hasTools expected {want_has}, got {}",
                            got.has_tools
                        ));
                    }
                    if !undef_equiv(&got.requested_tools, o.get("requestedTools")) {
                        return Out::Mismatch("requestedTools mismatch".into());
                    }
                    if !undef_equiv(&got.effective_messages, o.get("effectiveMessages")) {
                        return Out::Mismatch("effectiveMessages mismatch".into());
                    }
                    Out::Match
                }
            }
        }
        "buildToolAwareResult" => {
            let raw = args.first().unwrap_or(&Value::Null);
            let req = args.get(1).unwrap_or(&Value::Null);
            let id_seed = match opt_str_arg(args.get(2)) {
                Ok(s) => s,
                Err(o) => return o,
            };
            let ent = entropy_arg(args.get(3));
            match build_tool_aware_result(raw, req, id_seed.as_deref(), Some(&ent)) {
                Err(e) => Out::PortErr(e),
                Ok(got) => {
                    let Some(o) = exp.as_object() else {
                        return Out::Mismatch(format!("expected non-object {exp:?}"));
                    };
                    if got.content != *o.get("content").unwrap_or(&Value::Null) {
                        return Out::Mismatch(format!(
                            "content expected {:?}, got {:?}",
                            o.get("content"),
                            got.content
                        ));
                    }
                    let want_calls = decode_tool_calls(o.get("toolCalls"));
                    if got.tool_calls != want_calls {
                        return Out::Mismatch(format!(
                            "toolCalls expected {:?}, got {:?}",
                            o.get("toolCalls"),
                            got.tool_calls
                        ));
                    }
                    let want_finish = js_string(o.get("finishReason").unwrap_or(&Value::Null));
                    if got.finish_reason.as_str() != want_finish {
                        return Out::Mismatch(format!(
                            "finishReason expected {want_finish:?}, got {:?}",
                            got.finish_reason
                        ));
                    }
                    Out::Match
                }
            }
        }
        _ => Out::Skip,
    }
}

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches: Vec<String> = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let expected_err = case.get("error").and_then(Value::as_str);
        let expected = case.get("ok");

        // Error recordings have no `ok`; feed a placeholder so `run` still
        // dispatches (it only reads `ok` for comparisons).
        let out = run(fname, &args, expected.or(Some(&Value::Null)));

        match (expected_err, out) {
            (Some(want_err), Out::PortErr(got_err)) => {
                ran += 1;
                // Recordings store `error.message` (no `TypeError:` prefix);
                // the port carries the full V8-style reason.
                let got_norm = got_err
                    .strip_prefix("TypeError: ")
                    .unwrap_or(&got_err);
                if got_norm != want_err && got_err != want_err {
                    mismatches.push(format!(
                        "{fname} args={args:?}: error expected {want_err:?}, got {got_err:?}"
                    ));
                }
            }
            (Some(_), Out::Skip) => skipped += 1,
            (Some(want_err), other) => {
                ran += 1;
                mismatches.push(format!(
                    "{fname} args={args:?}: error expected {want_err:?}, got {other:?}"
                ));
            }
            (None, Out::Skip) => skipped += 1,
            (None, Out::Match) => ran += 1,
            (None, Out::Mismatch(m)) => {
                ran += 1;
                mismatches.push(format!("{fname} args={args:?}: {m}"));
            }
            (None, Out::PortErr(e)) => {
                ran += 1;
                mismatches.push(format!(
                    "{fname} args={args:?}: unexpected error {e:?}"
                ));
            }
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped} mismatches={}", mismatches.len());
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(20)].join("\n")
    );
    // Guard against silent decay: most of the corpus is representable.
    assert!(ran > total / 2, "only {ran}/{total} cases replayed");
}
