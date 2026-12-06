//! The Rust port of `open-sse/utils/reasoningContentInjector.js`.
//!
//! `injectReasoningContent({ provider, model, body })` — pure body transform.
//! Provider rules come from `PROVIDERS[p]?.reasoningInject`; the four registry
//! entries that define it (deepseek, minimax, minimax-cn, opencode) all use
//! `scope: "all"`, embedded here as a table.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const PLACEHOLDER: &str = " ";
const DEEPSEEK_V4_PRO: &str = "deepseek-v4-pro";

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()
        .filter(|o| o.len() == 1)
        .and_then(|o| o.get(key))
}

/// JS truthiness for wire values (markers included).
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(_) => {
            if is_undef(v) {
                return false;
            }
            if let Some(f) = js_bridge::js::as_number(v) {
                return f != 0.0 && !f.is_nan();
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return !units.is_empty();
            }
            true
        }
    }
}

/// `String(v)` coercion for the regex `.test()` argument.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                js_bridge::js::number_to_string(f)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if let Some(b) = marker(v, "$bytes").and_then(|b| b.as_array()) {
                b.iter()
                    .filter_map(|n| n.as_u64())
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            } else if marker(v, "$map").is_some() {
                "[object Map]".to_string()
            } else if marker(v, "$set").is_some() {
                "[object Set]".to_string()
            } else if marker(v, "$date").is_some() {
                "[object Date]".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS `ToPropertyKey` for registry lookups.
fn to_property_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    to_property_key(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                js_bridge::js::number_to_string(f)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else {
                js_to_string(v)
            }
        }
    }
}

fn undef_key(v: &Value) -> String {
    if is_undef(v) {
        "undefined".to_string()
    } else {
        to_property_key(v)
    }
}

/// `PROVIDERS[p]?.reasoningInject` — only four registry entries define it,
/// all `{ scope: "all" }`.
fn provider_rule(provider: &Value) -> Option<&'static str> {
    match undef_key(provider).as_str() {
        "deepseek" | "minimax" | "minimax-cn" | "opencode" => Some("all"),
        _ => None,
    }
}

/// ECMAScript `Canonicalize` for case-insensitive regex matching: the single
/// char of `toUppercase()` when it has exactly one, else the char itself.
fn canon(c: char) -> char {
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

fn canon_chars(s: &str) -> Vec<char> {
    s.chars().map(canon).collect()
}

fn ci_starts_with(text: &str, prefix: &str) -> bool {
    let t = canon_chars(text);
    let p = canon_chars(prefix);
    t.len() >= p.len() && t[..p.len()] == p[..]
}

fn ci_contains(text: &str, needle: &str) -> bool {
    let t = canon_chars(text);
    let n = canon_chars(needle);
    if n.is_empty() {
        return true;
    }
    t.windows(n.len()).any(|w| w == n)
}

/// `m?.role !== "assistant"` strict check.
fn is_assistant(m: &Value) -> bool {
    prop(m, "role")
        .and_then(|r| {
            js_bridge::js::string_units(r).map(|u| String::from_utf16_lossy(&u) == "assistant")
        })
        .unwrap_or(false)
}

/// `typeof rc === "string" && rc.length > 0` — any non-empty string.
fn has_reasoning(m: &Value) -> bool {
    match prop(m, "reasoning_content") {
        Some(Value::String(s)) => !s.is_empty(),
        Some(v) => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        None => false,
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) if !is_undef(v) => o.get(key),
        _ => None,
    }
}

fn should_inject(m: &Value, scope: &str) -> bool {
    if !is_assistant(m) {
        return false;
    }
    if has_reasoning(m) {
        return false;
    }
    if scope == "toolCalls" {
        return matches!(prop(m, "tool_calls"), Some(Value::Array(a)) if !a.is_empty());
    }
    true
}

/// `{ ...v }` — own-enumerable spread semantics for every wire type.
fn object_spread(v: &Value) -> Map<String, Value> {
    match v {
        Value::Object(o) if !is_undef(v) => {
            if marker(v, "$bytes").is_some() {
                // TypedArray/Buffer: indexed byte elements.
                return marker(v, "$bytes")
                    .and_then(|b| b.as_array())
                    .map(|items| {
                        items
                            .iter()
                            .enumerate()
                            .filter_map(|(i, n)| {
                                n.as_u64().map(|b| (i.to_string(), Value::from(b)))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
            // $num/$utf16 handled below via primitive paths only when reached
            // through string/number arms; marker objects that are not plain
            // objects spread to {} or indices.
            if marker(v, "$map").is_some()
                || marker(v, "$set").is_some()
                || marker(v, "$date").is_some()
                || marker(v, "$num").is_some()
                || marker(v, "$undefined").is_some()
            {
                return Map::new();
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return string_spread_units(&units);
            }
            o.clone()
        }
        Value::String(s) => string_spread_units(&s.encode_utf16().collect::<Vec<u16>>()),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        _ => Map::new(),
    }
}

/// `{ ...str }` iterates UTF-16 code units; lone surrogates stay lone.
fn string_spread_units(units: &[u16]) -> Map<String, Value> {
    units
        .iter()
        .enumerate()
        .map(|(i, &u)| {
            let val = if (0xD800..=0xDFFF).contains(&u) {
                serde_json::json!({ "$utf16": [u] })
            } else {
                Value::String(String::from_utf16_lossy(&[u]))
            };
            (i.to_string(), val)
        })
        .collect()
}

/// `{ ...m, reasoning_content: PLACEHOLDER }` — m is a plain object here.
fn inject_marker(m: &Value) -> Value {
    let mut out = object_spread(m);
    out.insert(
        "reasoning_content".to_string(),
        Value::String(PLACEHOLDER.to_string()),
    );
    Value::Object(out)
}

/// `body?.messages` truthiness gate, then `.map`.
fn apply_rule(body: &Value, scope: Option<&str>) -> Result<Value, String> {
    let Some(scope) = scope else {
        return Ok(body.clone());
    };
    let messages = prop(body, "messages");
    if !messages.is_some_and(truthy) {
        return Ok(body.clone());
    }
    let messages = messages.unwrap();
    let mapped = match messages {
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|m| {
                    if should_inject(m, scope) {
                        inject_marker(m)
                    } else {
                        m.clone()
                    }
                })
                .collect(),
        ),
        // Uint8Array.prototype.map: elements are numbers, never assistant —
        // the callback is the identity, so the result is an equal copy.
        Value::Object(_) if marker(messages, "$bytes").is_some() => messages.clone(),
        _ => {
            return Err("TypeError: body.messages.map is not a function".to_string());
        }
    };
    let mut out = object_spread(body);
    out.insert("messages".to_string(), mapped);
    Ok(Value::Object(out))
}

/// Port of `applyDeepSeekV4ProAlias`.
fn apply_deepseek_alias(provider: &Value, model: &Value, body: &Value) -> Value {
    let alias = {
        let key = undef_key(model);
        match key.as_str() {
            "deepseek-v4-pro-max" => Some(("enabled", Some("max"))),
            "deepseek-v4-pro-none" => Some(("disabled", None)),
            _ => None,
        }
    };
    let is_deepseek = matches!(provider, Value::String(s) if s == "deepseek");
    let Some((thinking_type, effort)) = alias.filter(|_| is_deepseek) else {
        return body.clone();
    };
    if !truthy(body) {
        return body.clone();
    }

    // extra_body: {...(body.extra_body || {}), thinking: {...(eb?.thinking || {}), type}}
    let eb_raw = prop(body, "extra_body")
        .filter(|v| truthy(v))
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    let thinking_raw = prop(&eb_raw, "thinking")
        .filter(|v| truthy(v))
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    let mut thinking = object_spread(&thinking_raw);
    thinking.insert("type".to_string(), Value::String(thinking_type.to_string()));
    let mut extra_body = object_spread(&eb_raw);
    extra_body.insert("thinking".to_string(), Value::Object(thinking));

    let mut next = object_spread(body);
    next.insert(
        "model".to_string(),
        Value::String(DEEPSEEK_V4_PRO.to_string()),
    );
    next.insert("extra_body".to_string(), Value::Object(extra_body));
    match effort {
        Some(e) => {
            next.insert("reasoning_effort".to_string(), Value::String(e.to_string()));
        }
        None => {
            next.shift_remove("reasoning_effort");
        }
    }
    Value::Object(next)
}

/// `MODEL_RULES.find(r => r.match(model))` — first match wins.
fn model_rule(model: &Value) -> Option<&'static str> {
    // match: m => /re/i.test(m || "") — falsy model tests ""
    if !truthy(model) {
        return None;
    }
    let s = js_to_string(model);
    if ci_starts_with(&s, "kimi-") {
        return Some("toolCalls");
    }
    if ci_contains(&s, "deepseek") {
        return Some("all");
    }
    None
}

/// Port of `injectReasoningContent` (`open-sse/utils/reasoningContentInjector.js:70`).
pub fn inject_reasoning_content(arg0: Value) -> Result<Value, String> {
    // Destructure { provider, model, body }: only null/undefined throw.
    if matches!(arg0, Value::Null) || is_undef(&arg0) {
        let kind = if matches!(arg0, Value::Null) {
            "object null' as it is null"
        } else {
            "undefined' as it is undefined"
        };
        return Err(format!(
            "TypeError: Cannot destructure property 'provider' of '{kind}."
        ));
    }
    let get = |key: &str| -> Value {
        match &arg0 {
            Value::Object(o) if !is_undef(&arg0) => {
                o.get(key).cloned().unwrap_or_else(js_bridge::js::undefined)
            }
            _ => js_bridge::js::undefined(),
        }
    };
    let provider = get("provider");
    let model = get("model");
    let body = get("body");

    // JS: const rule = providerRule || modelRule  (provider rule wins)
    let rule_scope = provider_rule(&provider).or_else(|| model_rule(&model));
    let next_body = apply_deepseek_alias(&provider, &model, &body);
    apply_rule(&next_body, rule_scope)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kimi_toolcalls_scope() {
        let body = serde_json::json!({"messages":[
            {"role":"assistant","content":"hi"},
            {"role":"assistant","content":"t","tool_calls":[{"id":1}]},
            {"role":"user","content":"u"}
        ]});
        let arg = serde_json::json!({"provider":"x","model":"kimi-k2","body":body});
        let out = inject_reasoning_content(arg).unwrap();
        let msgs = out["messages"].as_array().unwrap();
        assert!(msgs[0].get("reasoning_content").is_none());
        assert_eq!(msgs[1]["reasoning_content"], " ");
        assert!(msgs[2].get("reasoning_content").is_none());
    }

    #[test]
    fn deepseek_alias() {
        let body = serde_json::json!({"messages":[],"reasoning_effort":"low"});
        let arg =
            serde_json::json!({"provider":"deepseek","model":"deepseek-v4-pro-max","body":body});
        let out = inject_reasoning_content(arg).unwrap();
        assert_eq!(out["model"], "deepseek-v4-pro");
        assert_eq!(out["reasoning_effort"], "max");
        assert_eq!(out["extra_body"]["thinking"]["type"], "enabled");
    }

    #[test]
    fn destructure_null_throws() {
        assert!(inject_reasoning_content(Value::Null).is_err());
        assert!(inject_reasoning_content(js_bridge::js::undefined()).is_err());
    }
}
