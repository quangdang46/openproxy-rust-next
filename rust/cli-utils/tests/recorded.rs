//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API. `show_*` corpus rows record JS `undefined` returns;
//! the typed API returns the printed text, so those rows compare
//! `Ok(_)` against the `$undefined` marker.

use cli_utils::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn norm(v: &Value) -> Value {
    // `path.join` separator follows the recording machine (Windows
    // corpus) vs this POSIX machine; normalise '\' -> '/' both sides.
    fn desep(v: &Value) -> Value {
        match v {
            Value::String(s) => Value::String(s.replace('\\', "/")),
            Value::Array(a) => Value::Array(a.iter().map(desep).collect()),
            Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), desep(x))).collect()),
            _ => v.clone(),
        }
    }
    let v = &desep(v);
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => Value::from(f as i64),
            _ => v.clone(),
        },
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        _ => v.clone(),
    }
}

fn norm_err(e: &str) -> &str {
    e.strip_prefix("TypeError: ").or_else(|| e.strip_prefix("RangeError: ")).unwrap_or(e)
}

fn as_f64(v: &Value) -> Option<f64> {
    if let Some(n) = v.as_f64() { return Some(n); }
    match v.as_object().and_then(|o| o.get("$num")).and_then(Value::as_str) {
        Some("NaN") => Some(f64::NAN),
        Some("Infinity") => Some(f64::INFINITY),
        Some("-Infinity") => Some(f64::NEG_INFINITY),
        Some("-0") => Some(-0.0),
        Some(s) => s.parse::<f64>().ok(),
        None => None,
    }
}

fn as_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn as_string_vec(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a.iter().map(as_string).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() { continue; }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let Some(args) = case["args"].as_array() else { skipped += 1; continue; };
        let a = |i: usize| args.get(i).cloned().unwrap_or_else(|| serde_json::json!({"$undefined": true}));
        let result: Result<Value, String> = match case["fn"].as_str().unwrap_or_default() {
            "comboModelId" => combo_model_id(&a(0)),
            "showBox" => show_box(as_string(&a(0)), as_string(&a(1)), as_f64(&a(2))).map(|s| Value::String(s)),
            "showMenu" => show_menu(as_string(&a(0)), as_string_vec(&a(1)), args.get(2).filter(|v| !v.is_null()).map(|v| as_string(v))).map(|s| Value::String(s)),
            "showTable" => show_table(as_string_vec(&a(0)), &a(1)).map(|s| Value::String(s)),
            "showStatus" => show_status(as_string(&a(0)), args.get(1).and_then(Value::as_str).map(str::to_string)).map(|s| Value::String(s)),
            "showHeader" => show_header(as_string(&a(0)), as_string(&a(1))).map(|s| Value::String(s)),
            "truncate" => truncate(as_string(&a(0)), as_f64(&a(1)).unwrap_or(f64::NAN)).map(Value::String),
            "maskKey" => mask_key(as_string(&a(0))).map(|u| serde_json::json!({"$utf16": u})),
            "formatDate" => format_date(&a(0)).map(Value::String),
            "formatNumber" => format_number(as_f64(&a(0)).unwrap_or(f64::NAN)).map(Value::String),
            "formatBytes" => format_bytes(as_f64(&a(0)).unwrap_or(f64::NAN)).map(Value::String),
            "getRelativeTime" => get_relative_time(&a(0)).map(Value::String),
            "getPidFilePath" => get_pid_file_path(&a(0)),
            _ => { skipped += 1; continue; }
        };
        ran += 1;
        match (case.get("ok"), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(_) if expected.as_object().is_some_and(|o| o.contains_key("$undefined")) => {}
                Ok(actual) if norm(&actual) == norm(expected) => {}
                Ok(actual) if case["fn"] == "maskKey" => {
                    // Corpus records maskKey results either as a plain
                    // string or as {"$utf16": [...]} (lone surrogates);
                    // compare both sides as utf16 units.
                    let to_units = |x: &Value| -> Vec<u16> {
                        if let Some(u) = x.as_object().and_then(|o| o.get("$utf16")).and_then(Value::as_array) {
                            u.iter().filter_map(Value::as_u64).map(|n| n as u16).collect()
                        } else if let Some(s) = x.as_str() {
                            s.encode_utf16().collect()
                        } else { Vec::new() }
                    };
                    if to_units(&actual) != to_units(expected) {
                        mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"]));
                    }
                }
                Ok(actual) => mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"])),
                Err(e) => mismatches.push(format!("{}: expected ok {expected}, got error {e}", case["fn"])),
            },
            (_, Some(expected)) => match result {
                Err(e) if norm_err(&e) == expected.as_str().unwrap_or_default() || e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!("{}: expected error {expected}, got error {e}", case["fn"])),
                Ok(actual) => mismatches.push(format!("{}: expected error {expected}, got ok {actual}", case["fn"])),
            },
            _ => { ran -= 1; skipped += 1; }
        }
    }
    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 2000, "only {ran}/{total} cases replayed (skipped {skipped})");
    eprintln!("total={total} ran={ran} skipped={skipped} mismatches=0");
}
