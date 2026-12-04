//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `sanitizeText` in JS coerces `String(text ?? "")` before the regex.
//! The typed API takes `&str`, so each recorded arg is first coerced
//! with the JS `ToString` rules for the plain-JSON subset in this
//! corpus (`null`/`undefined` → `""`, numbers → JS number format,
//! booleans, arrays → `","`-join with null/undefined → `""`, objects
//! → `"[object Object]"`), then passed to [`sanitize_text`].

use cli_cmd_xaiVideo::sanitize_text;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// JS `ToString` for the plain-JSON subset in this corpus.
fn to_js_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(), // `?? ""` handles null/undefined
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                // f64: JS format differs only for large/small exponents;
                // the corpus uses simple values where Rust's Display is
                // close enough for this coercion path.
                let f = n.as_f64().unwrap();
                if f.fract() == 0.0 && f.abs() < 1e21 {
                    format!("{f:.0}")
                } else {
                    f.to_string()
                }
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) {
                // wire marker ($undefined/$num/$utf16/...) — not in this corpus
                return String::new();
            }
            "[object Object]".to_string()
        }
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
        if fname != "sanitizeText" {
            skipped += 1;
            continue;
        }
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = args.first().cloned().unwrap_or(Value::Null);
        if let Value::Object(o) = &arg {
            if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) {
                skipped += 1;
                continue;
            }
        }
        let input = to_js_string(&arg);
        let got = sanitize_text(&input);
        let want = case.get("ok").and_then(Value::as_str).unwrap_or("");
        ran += 1;
        if got != want {
            mismatches.push(format!(
                "sanitizeText({arg:?} -> {input:?}): expected {want:?}, got {got:?}"
            ));
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 10, "only {ran}/{total} recorded cases replayed");
}
