//! Replay the rust-anything recorded corpus (`cases.jsonl`, 943
//! `getThinkingLevels` cases) through the typed API.
//!
//! The cases were recorded against `index.cjs`'s `getThinkingLevels`,
//! which (a) applies the kiro early return via `kiroEffortPath`, then
//! (b) resolves caps via `provider-capabilities`'
//! `getCapabilitiesForModel` (two-phase: `resolveCapabilities` →
//! `$caps` | `$refine` → `refineCapabilities` with undefined
//! modalities/limits — no `__9rCatalogSource` was installed during
//! recording), then (c) calls the ported export. This harness reproduces
//! that orchestration exactly, using the provider-capabilities scaffold
//! port as the caps oracle.
//!
//! - Cases with wire-marker objects in args or expected output are
//!   skipped and counted.
//! - Recorded errors must match the `Err` text.

use provider_capabilities_rs::{js as caps_js, port as caps_port};
use serde_json::Value;
use thinking_levels_rs::{get_thinking_levels, kiro_effort_path};

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire-marker object
/// (single-key object whose key starts with `$`).
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

/// `provider-capabilities/index.cjs` `getCapabilitiesForModel` — the
/// two-phase resolve/refine dance with no catalog source installed.
fn capabilities_for_model(provider: &Value, model: &Value) -> Result<Value, String> {
    let stage = caps_port::resolve_capabilities(provider.clone(), model.clone())?;
    if let Some(o) = stage.as_object()
        && o.contains_key("$caps")
    {
        return Ok(stage["$caps"].clone());
    }
    let refine = &stage["$refine"];
    caps_port::refine_capabilities(
        refine["base"].clone(),
        refine["provider"].clone(),
        refine["model"].clone(),
        caps_js::undefined(),
        caps_js::undefined(),
    )
}

/// `index.cjs` `getThinkingLevels(provider, model)` end to end.
fn js_get_thinking_levels(provider: &Value, model: &Value) -> Result<Value, String> {
    // kiro early return — BEFORE caps resolution.
    if matches!(provider, Value::String(s) if s == "kiro")
        && kiro_effort_path(model).is_none()
    {
        return Ok(Value::Null);
    }
    let caps = capabilities_for_model(provider, model)?;
    get_thinking_levels(provider, model, &caps)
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
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        if fname != "getThinkingLevels" || args.iter().any(has_marker) {
            skipped += 1;
            continue;
        }
        let provider = args.first().cloned().unwrap_or(Value::Null);
        let model = args.get(1).cloned().unwrap_or(Value::Null);

        let ok = case.get("ok");
        if ok.is_some_and(has_marker) {
            skipped += 1;
            continue;
        }

        let actual = js_get_thinking_levels(&provider, &model);

        match (actual, case.get("error"), ok) {
            (Err(e), Some(expected), _) => {
                let emsg = expected.as_str().unwrap_or("");
                fn strip(s: &str) -> &str {
                    s.strip_prefix("TypeError: ")
                        .or_else(|| s.strip_prefix("RangeError: "))
                        .unwrap_or(s)
                }
                if strip(&e) == strip(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "getThinkingLevels({provider},{model}): error mismatch: \
                         expected {emsg}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "getThinkingLevels({provider},{model}): unexpected error {e} \
                 (recorded ok={ok:?})"
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "getThinkingLevels({provider},{model}): recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if &actual == ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "getThinkingLevels({provider},{model}): expected {}, got {actual}",
                        serde_json::to_string(ok).unwrap()
                    ));
                }
            }
            (Ok(_), None, None) => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only values)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 500, "only {ran} recorded cases replayed");
}
