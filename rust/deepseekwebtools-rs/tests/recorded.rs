//! Replay the rust-anything recorded corpus (`cases.jsonl`, staged oracle
//! contract) through the typed API.
//!
//! `Value` arguments pass through verbatim (markers keep their JS meaning).
//! Skips: non-string `text`/`id_seed`/`raw` arguments the typed `&str`
//! signatures cannot express. String results compare after the same lossy
//! UTF-16 decode the typed API performs; staged objects compare field-wise
//! (`stage`/`content`/`toolCalls`/`rawText`/`recognized`).

use serde_json::Value;
use webtools_rs::Entropy;

use deepseekwebtools_rs::{
    DeepSeekStage, build_tool_conversation_prompt, parse_deep_seek_tool_calls,
    serialize_deep_seek_tool_prompt,
};

const CASES: &str = include_str!("../cases.jsonl");

#[derive(Debug)]
enum Out {
    Skip,
    Match,
    Mismatch(String),
    PortErr(String),
}

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"))
}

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

fn arg_str(v: &Value) -> Result<String, Out> {
    if v.is_string() {
        Ok(js_string(v))
    } else {
        Err(Out::Skip)
    }
}

fn opt_str_arg(v: Option<&Value>) -> Result<Option<String>, Out> {
    match v {
        None => Ok(None),
        Some(v) if v.is_null() || is_undef(v) => Ok(None),
        Some(v) => arg_str(v).map(Some),
    }
}

/// Entropy arg: object → `{nonce: string?, now: number?}`; anything else →
/// empty (JS `entropy?.nonce` reads `undefined` on primitives/nullish).
fn entropy_arg(v: Option<&Value>) -> Entropy {
    let Some(v) = v else { return Entropy::default() };
    if v.is_null() || is_undef(v) {
        return Entropy::default();
    }
    let Some(o) = v.as_object() else {
        return Entropy::default();
    };
    Entropy {
        nonce: o
            .get("nonce")
            .and_then(js_bridge::js::string_units)
            .map(|u| String::from_utf16_lossy(&u)),
        now: o.get("now").and_then(js_num),
    }
}

/// `undefined`/absent/`null` expectation equivalence for optional keys.
fn undef_equiv(got: &Value, exp: Option<&Value>) -> bool {
    match exp {
        None | Some(Value::Null) => got.is_null() || is_undef(got),
        Some(e) if is_undef(e) => is_undef(got),
        Some(e) => got == e,
    }
}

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
    let Some(exp) = expected else { return Out::Skip };
    match fname {
        "serializeDeepSeekToolPrompt" => {
            let tools = args.first().unwrap_or(&Value::Null);
            let ent = entropy_arg(args.get(1));
            match serialize_deep_seek_tool_prompt(tools, Some(&ent)) {
                Err(e) => Out::PortErr(e),
                Ok(got) => cmp_str(&got, exp),
            }
        }
        "buildToolConversationPrompt" => {
            let msgs = args.first().unwrap_or(&Value::Null);
            let tsp = args.get(1).unwrap_or(&Value::Null);
            match build_tool_conversation_prompt(msgs, tsp) {
                Err(e) => Out::PortErr(e),
                Ok(got) => cmp_str(&got, exp),
            }
        }
        "parseDeepSeekToolCalls" => {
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
            // fork_dsml: $undefined/absent → None; anything else verbatim.
            let fork = args.get(4).filter(|v| !v.is_null() && !is_undef(v));
            match parse_deep_seek_tool_calls(
                &text,
                id_seed.as_deref(),
                req,
                Some(&ent),
                fork,
            ) {
                Err(e) => Out::PortErr(e),
                Ok(got) => {
                    let Some(o) = exp.as_object() else {
                        return Out::Mismatch(format!("expected non-object {exp:?}"));
                    };
                    let want_stage = match o.get("stage").and_then(Value::as_str) {
                        Some("parsed") => DeepSeekStage::Parsed,
                        Some("bound") => DeepSeekStage::Bound,
                        _ => DeepSeekStage::None,
                    };
                    if got.stage != want_stage {
                        return Out::Mismatch(format!(
                            "stage expected {:?}, got {:?}",
                            o.get("stage"),
                            got.stage
                        ));
                    }
                    if got.content != *o.get("content").unwrap_or(&Value::Null) {
                        return Out::Mismatch(format!(
                            "content expected {:?}, got {:?}",
                            o.get("content"),
                            got.content
                        ));
                    }
                    if got.tool_calls != *o.get("toolCalls").unwrap_or(&Value::Null) {
                        return Out::Mismatch(format!(
                            "toolCalls expected {:?}, got {:?}",
                            o.get("toolCalls"),
                            got.tool_calls
                        ));
                    }
                    // rawText: present string on parsed/bound, absent on none.
                    match o.get("rawText") {
                        Some(rt) => {
                            let want = js_string(rt);
                            if got.raw_text.as_deref() != Some(want.as_str()) {
                                return Out::Mismatch(format!(
                                    "rawText expected {want:?}, got {:?}",
                                    got.raw_text
                                ));
                            }
                        }
                        None => {
                            if got.raw_text.is_some() {
                                return Out::Mismatch(format!(
                                    "rawText expected absent, got {:?}",
                                    got.raw_text
                                ));
                            }
                        }
                    }
                    if !undef_equiv(
                        got.recognized.as_ref().unwrap_or(&Value::Null),
                        o.get("recognized"),
                    ) {
                        return Out::Mismatch(format!(
                            "recognized expected {:?}, got {:?}",
                            o.get("recognized"),
                            got.recognized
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

        let out = run(fname, &args, expected.or(Some(&Value::Null)));

        match (expected_err, out) {
            (Some(want_err), Out::PortErr(got_err)) => {
                ran += 1;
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
    assert!(ran > 0, "no cases replayed");
}
