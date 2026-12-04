//! Replay the rust-anything `cases.jsonl` oracle corpus through the typed
//! API. Cases needing JS-only coercions (wire markers inside bodies, JS
//! `Map`/`Set`/`$utf16` tool-name maps, non-string `userId`) are skipped
//! and counted — see src/lib.rs "Documented divergences".

use claude_cloaking_rs::*;
use serde_json::Value;
use std::collections::HashMap;

fn is_marker(v: &Value, key: &str) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key(key))
}

fn is_undef_marker(v: &Value) -> bool {
    is_marker(v, "$undefined")
}

/// Any single-key `$…` wire marker anywhere in the value.
fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(contains_marker)
        }
        Value::Array(items) => items.iter().any(contains_marker),
        _ => false,
    }
}

/// Decode the JS `Map<string, unknown>` toolNameMap arg: `null`/absent →
/// `None`; `{"$map":[[k,v],…]}` → `ToolNameMap`; anything else → skip.
fn map_arg(v: Option<&Value>) -> Result<Option<ToolNameMap>, ()> {
    match v {
        None => Ok(None),
        Some(v) if is_undef_marker(v) || v.is_null() => Ok(None),
        Some(v) => {
            let entries = v
                .as_object()
                .and_then(|o| (o.len() == 1).then(|| o.get("$map")).flatten())
                .and_then(Value::as_array)
                .ok_or(())?;
            let mut map = HashMap::new();
            for pair in entries {
                let arr = pair.as_array().ok_or(())?;
                if arr.len() != 2 {
                    return Err(());
                }
                let k = arr[0].as_str().ok_or(())?;
                if contains_marker(&arr[1]) {
                    return Err(());
                }
                map.insert(k.to_string(), arr[1].clone());
            }
            Ok(Some(map))
        }
    }
}

/// `ok` may be the `{"$passthrough":true}` identity marker → expect `None`.
fn passthrough_marker(v: &Value) -> bool {
    is_marker(v, "$passthrough")
}

#[test]
fn replay_cases() {
    let corpus = include_str!("../cases.jsonl");
    let (mut total, mut replayed, mut skipped) = (0usize, 0usize, 0usize);
    let mut failures: Vec<String> = Vec::new();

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

        // Out: the typed result, or the expected error.
        enum Out {
            Opt(Option<Value>),
            Sid(Option<String>),
            Err(String),
        }

        let out: Result<Out, ()> = (|| {
            match fn_name {
                "extractClaudeSessionIdFromUserId" => {
                    // &str API: only plain-string args replay; JS non-string
                    // inputs yield null anyway but are unrepresentable.
                    match arg(0) {
                        Some(Value::String(s)) if !contains_marker(arg(0).unwrap()) => {
                            Ok(Out::Sid(extract_claude_session_id_from_user_id(s)))
                        }
                        _ => Err(()),
                    }
                }
                "decloakToolNames" | "decloakStreamChunk" => {
                    let body = arg(0).ok_or(())?;
                    if contains_marker(body) {
                        return Err(());
                    }
                    let map = map_arg(arg(1))?;
                    let r = if fn_name == "decloakToolNames" {
                        decloak_tool_names(body, map.as_ref())
                    } else {
                        decloak_stream_chunk(body, map.as_ref())
                    };
                    Ok(Out::Opt(r))
                }
                // cloakClaudeTools stays in the napi-compat scaffold.
                _ => Err(()),
            }
        })();

        let Ok(out) = out else {
            skipped += 1;
            continue;
        };

        let has_error = case.get("error").is_some();
        let pass = if has_error {
            matches!(&out, Out::Err(e) if *e == case["error"].as_str().unwrap_or(""))
        } else {
            let ok = &case["ok"];
            if contains_marker(ok) && !passthrough_marker(ok) {
                skipped += 1;
                continue;
            }
            match (&out, ok) {
                (Out::Sid(s), Value::Null) => s.is_none(),
                (Out::Sid(s), Value::String(e)) => s.as_deref() == Some(e.as_str()),
                (Out::Sid(_), _) => false,
                // None = identity passthrough → JS returns args[0]
                // (the recorded `ok` is the post-identity original value,
                // or the $passthrough marker on pre-identity recordings).
                (Out::Opt(None), _) => *ok == args[0] || passthrough_marker(ok),
                (Out::Opt(Some(v)), e) => v == e,
                (Out::Err(_), _) => false,
            }
        };

        if pass {
            replayed += 1;
        } else {
            failures.push(format!(
                "{} args={}",
                fn_name,
                serde_json::to_string(&args).unwrap_or_default()
            ));
        }
    }

    eprintln!(
        "recorded: total={} replayed={} skipped={} failures={}",
        total,
        replayed,
        skipped,
        failures.len()
    );
    for f in failures.iter().take(20) {
        eprintln!("  FAIL {f}");
    }
    assert!(failures.is_empty(), "{} recorded cases diverged", failures.len());
    assert!(replayed > 50, "replayed too few cases: {replayed}");
}
