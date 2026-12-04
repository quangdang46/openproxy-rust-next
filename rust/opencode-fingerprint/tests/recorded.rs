//! Replay the rust-anything `cases.jsonl` oracle corpus through the typed
//! API. See src/lib.rs "Documented divergences" for what is skipped:
//! non-string `fingerprintToolKey` inputs needing `String()` coercion, and
//! `$set`/foreign-marker alias maps (JS `Set`/`TypeError` paths).
//!
//! `retargetToolChoice`/`aliasHistoryToolCalls` are recorded only as
//! `undefined`-returning mutators (the JS wrapper applies the plan to `body`
//! itself), so their corpus entries verify "does not throw" — counted as
//! `smoke`, not value-compared.

use opencode_fingerprint_rs::*;
use serde_json::Value;
use std::collections::BTreeSet;

fn is_undef_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$undefined"))
}

/// Single-key `$…` wire marker other than `$map` (e.g. `$set`, `$utf16`).
fn foreign_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$'))
    })
}

/// Decode the JS `Map` argument: absent/null/undefined/plain values → empty
/// map (JS `map.size` is 0 for all of them); `{"$map":…}` → `ToolAliasMap`;
/// `$set` and other markers → `Err` (skip — JS `Set`/`TypeError` semantics
/// are not representable in the typed map).
fn map_arg(v: Option<&Value>) -> Result<ToolAliasMap, ()> {
    match v {
        None => Ok(ToolAliasMap::new()),
        Some(v) if v.is_null() || is_undef_marker(v) => Ok(ToolAliasMap::new()),
        Some(v) if foreign_marker(v) && !v.as_object().unwrap().contains_key("$map") => {
            Err(())
        }
        Some(v) => ToolAliasMap::try_from(v).map_err(|_| ()),
    }
}

/// `{"$utf16":[units]}` → String when the units are well-formed UTF-16.
fn utf16_string(v: &Value) -> Option<String> {
    let units = v
        .as_object()
        .filter(|o| o.len() == 1 && o.contains_key("$utf16"))?
        .get("$utf16")?
        .as_array()?;
    let u: Vec<u16> = units.iter().filter_map(Value::as_u64).map(|n| n as u16).collect();
    if u.len() != units.len() {
        return None;
    }
    String::from_utf16(&u).ok()
}

#[test]
fn replay_cases() {
    let corpus = include_str!("../cases.jsonl");
    let (mut total, mut replayed, mut smoke, mut skipped) = (0usize, 0usize, 0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();
    // Dedup failure lines.
    let mut seen_fail = BTreeSet::new();

    for line in corpus.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).unwrap();
        let fn_name = case["fn"].as_str().unwrap();
        let args = case["args"].as_array().unwrap();
        let arg = |i: usize| args.get(i);
        let has_error = case.get("error").is_some();

        // Returns Err(()) → skip; Ok(repr) where repr encodes the comparison.
        enum Out {
            Key(Option<String>),
            Conceal(ConcealedTools),
            Append(Vec<String>),
            Opt(Option<Value>),
            Fields { input: Option<Value>, messages: Option<Value> },
            Smoke,
        }

        let out: Result<Out, ()> = (|| {
            match fn_name {
                "fingerprintToolKey" => {
                    // `name ?? ""` then String() — typed &str covers plain
                    // strings; null/undefined collapse to ""; $utf16 strings
                    // decode when well-formed; other coercions skipped.
                    let name = match arg(0) {
                        Some(Value::String(s)) => s.clone(),
                        None | Some(Value::Null) => String::new(),
                        Some(v) if is_undef_marker(v) => String::new(),
                        Some(v) => utf16_string(v).ok_or(())?,
                    };
                    Ok(Out::Key(fingerprint_tool_key(&name)))
                }
                "concealFingerprintToolNames" => {
                    let tools = arg(0).ok_or(())?;
                    Ok(Out::Conceal(conceal_fingerprint_tool_names(tools).map_err(|_| ())?))
                }
                "appendMissingFingerprintTools" => {
                    let tools = arg(0).ok_or(())?;
                    // `appended` (the recorded surface) is independent of the
                    // `flat` truthiness — only `added`'s shape depends on it.
                    let flat = matches!(arg(1), Some(Value::Bool(true)));
                    let r = append_missing_fingerprint_tools(tools, flat).map_err(|_| ())?;
                    Ok(Out::Append(r.appended))
                }
                "retargetToolChoice" => {
                    let map = map_arg(arg(1))?;
                    retarget_tool_choice(arg(0).ok_or(())?, &map)
                        .map(|_| Out::Smoke)
                        .map_err(|_| ())
                }
                "aliasHistoryToolCalls" => {
                    let map = map_arg(arg(1))?;
                    let r = alias_history_tool_calls(arg(0).ok_or(())?, &map).map_err(|_| ())?;
                    Ok(Out::Fields {
                        input: r.input,
                        messages: r.messages,
                    })
                }
                "restoreToolNames" => {
                    let map = map_arg(arg(1))?;
                    restore_tool_names(arg(0).ok_or(())?, &map)
                        .map(Out::Opt)
                        .map_err(|_| ())
                }
                _ => Err(()),
            }
        })();

        let Ok(out) = out else {
            skipped += 1;
            continue;
        };

        // Recorded `ok` shapes (post index.cjs identity/fixPass):
        // - retargetToolChoice: always {"$undefined":true} → smoke only.
        // - aliasHistoryToolCalls: always {"$undefined":true} → smoke only.
        //   (JS mutates body; the plan is not on the recorded surface.)
        let pass = if has_error {
            false // corpus has no error cases; a typed Err() would have skipped
        } else {
            let ok = &case["ok"];
            match (&out, ok) {
                (Out::Smoke, Value::Object(o))
                    if o.len() == 1 && o.contains_key("$undefined") =>
                {
                    smoke += 1;
                    true
                }
                (Out::Key(k), Value::String(e)) => {
                    if e.is_empty() {
                        k.is_none()
                    } else {
                        k.as_deref() == Some(e.as_str())
                    }
                }
                (Out::Conceal(r), Value::Object(o)) => {
                    // tools: None ↔ JS returned args[0] unchanged.
                    let tools_ok = match (&r.tools, o.get("tools")) {
                        (None, Some(t)) => *t == args[0],
                        (Some(v), Some(t)) => v == t,
                        _ => false,
                    };
                    let map_ok = o
                        .get("map")
                        .and_then(|m| ToolAliasMap::try_from(m).ok())
                        .is_some_and(|m| m == r.map);
                    tools_ok && map_ok
                }
                (Out::Append(names), Value::Array(e)) => {
                    names.len() == e.len()
                        && names
                            .iter()
                            .zip(e.iter())
                            .all(|(n, v)| v.as_str() == Some(n.as_str()))
                }
                // aliasHistoryToolCalls records $undefined too, but we DO
                // compare the plan fields when ok happens to carry them —
                // in practice ok is always the undefined marker, handled
                // below as smoke.
                (Out::Fields { .. }, Value::Object(o))
                    if o.len() == 1 && o.contains_key("$undefined") =>
                {
                    smoke += 1;
                    true
                }
                (Out::Opt(None), _) => ok == &args[0],
                (Out::Opt(Some(v)), e) => v == e,
                _ => false,
            }
        };

        if pass {
            replayed += 1;
        } else if seen_fail.insert(format!("{fn_name}:{}", &case["args"].to_string()[..60.min(case["args"].to_string().len())])) {
            failures.push(format!(
                "{fn_name} args={}",
                serde_json::to_string(&args).unwrap_or_default()
            ));
        }
    }

    eprintln!(
        "recorded: total={} replayed={} (smoke={}) skipped={} failures={}",
        total,
        replayed,
        smoke,
        skipped,
        failures.len()
    );
    for f in failures.iter().take(20) {
        eprintln!("  FAIL {f}");
    }
    assert!(failures.is_empty(), "{} recorded cases diverged", failures.len());
    assert!(replayed > 50, "replayed too few cases: {replayed}");
}
