//! Replay the rust-anything recorded corpus (`cases.jsonl`, 120 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is `build_create_table_sql(&str, &TableDef) -> String`.
//! This harness decodes the recorded `(name, def)` pair into that shape
//! for every case the typed domain can represent:
//!
//! - `name`: JS `ToString` reproduced for plain JSON (string/number/
//!   bool/null/array-join/object→`"[object Object]"`).
//! - `def`: must be a plain JSON object (non-object defs make the JS
//!   original throw — recorded as `error`, not `ok`).
//! - `columns`: object → `(key, ToString(value))` pairs in insertion
//!   order (the builder applies `Object.entries` integer-key ordering);
//!   array → index keys; string → per-code-unit index keys;
//!   number/bool → no entries. `null`/missing → JS throw → skipped.
//! - `primaryKey`: absent/falsy-primitive → `None`; non-empty string →
//!   `Some`; other truthy non-strings (`5`, `[1,2]`, `{}`) and wire
//!   markers → skipped (documented divergences).
//!
//! Wire-marker objects (`$utf16`, `$bytes`, `$num`, `$map`, `$set`,
//! `$date`, `$bigint`, `$undefined`, `$object`) anywhere in the input
//! are skipped — plain `serde_json::Value` cannot express them.

use lib_db::{build_create_table_sql, TableDef};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Single-key object whose only key starts with `$` — a wire marker.
fn is_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
}

fn contains_marker(v: &Value) -> bool {
    is_marker(v)
        || v.as_array().is_some_and(|a| a.iter().any(contains_marker))
        || v.as_object().is_some_and(|o| o.values().any(contains_marker))
}

/// JS truthiness for plain `serde_json::Value`.
fn js_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64().is_none_or(|f| f == 0.0 || f.is_nan()),
        Value::String(s) => s.is_empty(),
        Value::Array(_) | Value::Object(_) => false,
    }
}

/// JS `ToString` for the plain-JSON subset (no markers — callers check
/// `contains_marker` first).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
        }
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// Decode `def.columns` into `(name, sql)` pairs. `Err(())` = JS throws
/// or shape unrepresentable.
fn decode_columns(v: Option<&Value>) -> Result<Vec<(String, String)>, ()> {
    let Some(v) = v else { return Err(()) }; // missing → Object.entries(undefined) throws
    if v.is_null() {
        return Err(());
    }
    match v {
        Value::Object(o) => Ok(o
            .iter()
            .map(|(k, val)| (k.clone(), js_to_string(val)))
            .collect()),
        Value::Array(items) => Ok(items
            .iter()
            .enumerate()
            .map(|(i, val)| (i.to_string(), js_to_string(val)))
            .collect()),
        Value::String(s) => Ok(s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| (i.to_string(), String::from_utf16_lossy(&[u])))
            .collect()),
        // numbers/bools → no own enumerable keys → `()`.
        Value::Number(_) | Value::Bool(_) => Ok(Vec::new()),
        _ => Err(()),
    }
}

/// Decode `(name, def)` into `(String, TableDef)`. `Err(())` = skip.
fn decode(args: &[Value]) -> Result<(String, TableDef), ()> {
    let name_v = args.first().ok_or(())?;
    let def_v = args.get(1).ok_or(())?;
    if contains_marker(name_v) || contains_marker(def_v) {
        return Err(());
    }
    let name = js_to_string(name_v);
    let Value::Object(def) = def_v else {
        return Err(()); // non-object def → JS TypeError (no `ok` cases)
    };
    let columns = decode_columns(def.get("columns"))?;
    let primary_key = match def.get("primaryKey") {
        None => None,
        Some(v) if js_falsy(v) => None,
        Some(Value::String(s)) => Some(s.clone()),
        // Truthy non-strings (`5`, `[1,2]`, `{}`, `true`) — documented
        // divergence, unrepresentable in `Option<String>` semantics here.
        Some(_) => return Err(()),
    };
    Ok((
        name,
        TableDef {
            columns,
            primary_key,
        },
    ))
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
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok").and_then(Value::as_str) else {
            // Recorded JS throw — unrepresentable in the typed API.
            skipped += 1;
            continue;
        };
        let (name, def) = match decode(args) {
            Ok(d) => d,
            Err(()) => {
                skipped += 1;
                continue;
            }
        };
        replayed += 1;
        let actual = build_create_table_sql(&name, &def);
        if actual != expected {
            mismatches.push(format!("{case} → got {actual:?}, want {expected:?}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    // 120 cases, mostly JS-throw/marker fuzz; ~18 are representable.
    assert!(replayed >= 15, "only {replayed} cases replayed");
}
