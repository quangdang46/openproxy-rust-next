//! Replay the rust-anything recorded corpus (`cases.jsonl`, 88 cases
//! generated against the JS original) through the typed API.
//!
//! - `catalog` (arg 0) is `&Value`; cases whose catalog contains wire
//!   markers (`$num`, `$undefined`, …) are skipped — plain-JSON catalog
//!   semantics are preserved, marker objects are not.
//! - `entries` (arg 1) must be a JSON array — JS also iterates strings
//!   and throws on non-iterables, neither representable in
//!   `&[CatalogEntry]`. Elements that are `null` or wire-marker objects
//!   reproduce JS destructure `TypeError`s and are skipped; every other
//!   element goes through [`CatalogEntry::from_value`].
//! - Expected `ok` results compare against `ModelCatalog::to_value()`;
//!   expected `error` cases assert `build_catalog` returns `Err` (the
//!   preserved JS error paths: null catalog, non-iterable
//!   `modalities.input`, `current` TypeErrors, non-string model).

use modelcatalog_rs::{build_catalog, CatalogEntry};
use serde_json::Value;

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

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut skipped_entries_shape = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        assert_eq!(case["fn"], "build");
        let args = case["args"].as_array().expect("args array");
        let catalog = &args[0];
        let entries_arg = &args[1];
        let expected = &case["ok"];

        if contains_marker(catalog) {
            skipped_marker += 1;
            continue;
        }
        // entries must be an array of plain-JSON elements; `null` and
        // wire-marker elements reproduce JS destructure TypeErrors the
        // typed slice cannot express.
        let Value::Array(raw_entries) = entries_arg else {
            skipped_entries_shape += 1;
            continue;
        };
        if raw_entries.iter().any(|e| e.is_null() || contains_marker(e)) {
            skipped_entries_shape += 1;
            continue;
        }
        let entries: Vec<CatalogEntry> = raw_entries
            .iter()
            .map(|e| CatalogEntry::from_value(e).expect("non-null entry"))
            .collect();

        replayed += 1;
        let actual = build_catalog(catalog, &entries);
        match expected {
            Value::Null if case.get("error").is_some() => {
                if actual.is_ok() {
                    mismatches += 1;
                    eprintln!("MISMATCH expected error, got ok: args={args:?}");
                }
            }
            expected_ok => {
                let Ok(out) = actual else {
                    mismatches += 1;
                    eprintln!("MISMATCH expected ok, got err: args={args:?} err={actual:?}");
                    continue;
                };
                if &out.to_value() != expected_ok {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH args={args:?}\n  expected={expected_ok}\n  got={}",
                        out.to_value()
                    );
                }
            }
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} \
         skipped_entries_shape={skipped_entries_shape} mismatches={mismatches}"
    );
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    // 19/88 replayed: the corpus is mostly JS `entries`-iterable fuzz
    // (non-array args → "value is not iterable" errors, string args →
    // char iteration), unrepresentable in `&[CatalogEntry]`.
    assert!(replayed >= 15, "only {replayed} cases replayed");
}
