//! Port of `open-sse/services/provider.js`.
//!
//! `PROVIDERS` is embedded as `providers.json` (snapshot of
//! `open-sse/providers/index.js` @ the port commit — regenerate with
//! `gen-providers-json.mjs` when the registry changes).

use serde_json::{Map, Value, json};
use std::sync::LazyLock;

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                return f != 0.0 && !f.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            !is_undef(v)
        }
    }
}

/// Property read: objects only; `undefined`-valued keys read as absent
/// (matches `obj.k !== undefined` checks used throughout).
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

fn js_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        _ => js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u)),
    }
}

fn js_strict_eq(a: Option<&Value>, b: &Value) -> bool {
    match a {
        None => is_undef(b),
        Some(x) => strict_eq_val(x, b),
    }
}

fn strict_eq_val(a: &Value, b: &Value) -> bool {
    if is_undef(a) || is_undef(b) {
        return is_undef(a) && is_undef(b);
    }
    match (js_bridge::js::as_number(a), js_bridge::js::as_number(b)) {
        (Some(x), Some(y)) => return x == y,
        (Some(_), None) | (None, Some(_)) => return false,
        (None, None) => {}
    }
    match (js_str(a), js_str(b)) {
        (Some(x), Some(y)) => return x == y,
        (Some(_), None) | (None, Some(_)) => return false,
        (None, None) => {}
    }
    a == b
}

/// JS `String(v)` for object-key coercion (`PROVIDERS[v]`).
fn js_key_string(v: &Value) -> String {
    js_to_string(v)
}

fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() || is_undef(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(x) = js_bridge::js::as_number(v) {
                    return js_bridge::js::number_to_string(x);
                }
                if let Some(u) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&u);
                }
            }
            "[object Object]".to_string()
        }
    }
}

fn type_error_reading(recv: &str, key: &str) -> String {
    format!("TypeError: Cannot read properties of {recv} (reading '{key}')")
}

fn type_error_not_fn(recv: &str) -> String {
    format!("TypeError: {recv} is not a function")
}

// ---- embedded PROVIDERS -----------------------------------------------------

static PROVIDERS: LazyLock<Value> = LazyLock::new(|| {
    js_bridge::js::from_json(include_str!("../providers.json")).expect("providers.json")
});

/// `PROVIDERS[key]` — JS semantics: inherited props (`__proto__`, `constructor`,
/// …) yield the prototype/function, which always has `undefined` `.format` /
/// `.transports`, coincidentally matching the `PROVIDERS.openai` fallback for
/// `getTargetFormat` and `null` for `resolveTransport`. Own keys only here.
fn providers_get(key: &str) -> Option<&Value> {
    PROVIDERS.get(key).filter(|v| !v.is_null())
}

fn providers_lookup(v: &Value) -> Option<Value> {
    providers_get(&js_key_string(v)).cloned()
}

// ---- exports -----------------------------------------------------------------

/// `resolveOpenAICompatibleApiType(provider, credentials)`.
pub fn resolve_openai_compatible_api_type(
    provider: Value,
    credentials: Value,
) -> Result<Value, String> {
    // `credentials?.providerSpecificData?.apiType`
    let stored = prop(
        prop(&credentials, "providerSpecificData").unwrap_or(&Value::Null),
        "apiType",
    );
    if let Some(s) = stored
        && (js_str(s).as_deref() == Some("chat") || js_str(s).as_deref() == Some("responses"))
    {
        return Ok(s.clone());
    }
    // `typeof provider === "string" && provider.includes("responses")`
    let is_str = js_str(&provider).is_some();
    if is_str {
        let p = js_str(&provider).unwrap_or_default();
        if p.contains("responses") {
            return Ok(json!("responses"));
        }
    }
    Ok(json!("chat"))
}

/// `detectFormat(body)`.
pub fn detect_format(body: Value) -> Result<Value, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "input"));
    }
    if is_undef(&body) {
        return Err(type_error_reading("undefined", "input"));
    }

    // `body.input && (Array.isArray || typeof string) && !body.messages`
    let input = prop(&body, "input");
    if let Some(inp) = input
        && js_truthy(inp)
        && (matches!(inp, Value::Array(_)) || js_str(inp).is_some())
        && !prop(&body, "messages").is_some_and(js_truthy)
    {
        return Ok(json!("openai-responses"));
    }

    // `body.request?.contents && body.userAgent === "antigravity"`
    let req_contents = prop(&body, "request").and_then(|r| prop(r, "contents"));
    if let Some(rc) = req_contents
        && js_truthy(rc)
        && js_strict_eq(prop(&body, "userAgent"), &json!("antigravity"))
    {
        return Ok(json!("antigravity"));
    }

    // `body.contents && Array.isArray(body.contents)`
    if let Some(c) = prop(&body, "contents")
        && js_truthy(c)
        && matches!(c, Value::Array(_))
    {
        return Ok(json!("gemini"));
    }

    // OpenAI-specific indicators — mixed truthy / !==undefined checks.
    let openai_indicators = [
        ("stream_options", Check::Truthy),
        ("response_format", Check::Truthy),
        ("logprobs", Check::Defined),
        ("top_logprobs", Check::Defined),
        ("n", Check::Defined),
        ("presence_penalty", Check::Defined),
        ("frequency_penalty", Check::Defined),
        ("logit_bias", Check::Truthy),
        ("user", Check::Truthy),
    ];
    for (key, chk) in openai_indicators {
        let v = prop(&body, key);
        let hit = match chk {
            Check::Truthy => v.is_some_and(js_truthy),
            Check::Defined => v.is_some(),
        };
        if hit {
            return Ok(json!("openai"));
        }
    }

    // Claude block.
    let msgs = prop(&body, "messages");
    if let Some(m) = msgs
        && js_truthy(m)
        && let Value::Array(arr) = m
    {
        let first = arr.first();
        let fcontent = first.and_then(|f| prop(f, "content"));
        if let Some(fc) = fcontent
            && js_truthy(fc)
            && let Value::Array(content) = fc
        {
            let first_content = content.first();
            let fc_type = first_content.and_then(|c| prop(c, "type"));
            if js_strict_eq(fc_type, &json!("text")) && !model_includes_slash(&body)? {
                if prop(&body, "system").is_some_and(js_truthy)
                    || prop(&body, "anthropic_version").is_some_and(js_truthy)
                {
                    return Ok(json!("claude"));
                }
                // Three eager `.some()` passes — each stops at first match,
                // each throws on a null element it reaches.
                let has_claude_image = some_pass(content, |c| {
                    js_strict_eq(prop(c, "type"), &json!("image"))
                        && js_strict_eq(
                            prop(prop(c, "source").unwrap_or(&Value::Null), "type"),
                            &json!("base64"),
                        )
                })?;
                let has_openai_image = some_pass(content, |c| {
                    js_strict_eq(prop(c, "type"), &json!("image_url"))
                        && prop(c, "image_url")
                            .and_then(|iu| prop(iu, "url"))
                            .is_some_and(js_truthy)
                })?;
                let has_claude_tool = some_pass(content, |c| {
                    js_strict_eq(prop(c, "type"), &json!("tool_use"))
                        || js_strict_eq(prop(c, "type"), &json!("tool_result"))
                })?;
                if has_claude_image {
                    return Ok(json!("claude"));
                }
                if has_openai_image {
                    return Ok(json!("openai"));
                }
                if has_claude_tool {
                    return Ok(json!("claude"));
                }
            }
        }
        // `body.system !== undefined || body.anthropic_version` (truthy)
        if prop(&body, "system").is_some()
            || prop(&body, "anthropic_version").is_some_and(js_truthy)
        {
            return Ok(json!("claude"));
        }
    }

    Ok(json!("openai"))
}

enum Check {
    Truthy,
    Defined,
}

/// `arr.some(pred)` with `c.type` throwing on null elements (V8 message).
fn some_pass(arr: &[Value], pred: impl Fn(&Value) -> bool) -> Result<bool, String> {
    for c in arr {
        if c.is_null() {
            return Err(type_error_reading("null", "type"));
        }
        if is_undef(c) {
            return Err(type_error_reading("undefined", "type"));
        }
        if pred(c) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `body.model?.includes("/")` — undefined→falsy; strings search; arrays use
/// `Array.prototype.includes`; other values throw `includes is not a function`.
fn model_includes_slash(body: &Value) -> Result<bool, String> {
    let Some(model) = prop(body, "model") else {
        return Ok(false); // undefined → `!undefined` → enters branch
    };
    if model.is_null() {
        return Ok(false); // `null?.includes` short-circuits → undefined
    }
    if let Some(u) = js_bridge::js::string_units(model) {
        let needle = lit("/");
        return Ok(js_bridge::utf16::index_of(&u, &needle, 0).is_some());
    }
    if let Value::Array(a) = model {
        // Array.prototype.includes — SameValueZero vs "/"
        return Ok(a.iter().any(|x| {
            if let Some(s) = js_str(x) {
                s == "/"
            } else {
                strict_eq_val(x, &json!("/"))
            }
        }));
    }
    if matches!(model, Value::Object(_)) {
        return Err(type_error_not_fn("body.model.includes"));
    }
    // numbers/bools: `.includes` is undefined → call throws
    Err(type_error_not_fn("body.model.includes"))
}

fn lit(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `isLastMessageFromUser(body)`.
pub fn is_last_message_from_user(body: Value) -> Result<Value, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "messages"));
    }
    if is_undef(&body) {
        return Err(type_error_reading("undefined", "messages"));
    }
    // `body.messages || body.contents`
    let messages = {
        let m = prop(&body, "messages");
        match m {
            Some(v) if js_truthy(v) => v,
            _ => match prop(&body, "contents") {
                Some(v) => v,
                None => &Value::Null,
            },
        }
    };
    // `!messages?.length` — length read on any value
    let len = js_length(messages);
    if !len.is_some_and(|l| js_truthy(&l)) {
        return Ok(json!(true));
    }
    // `messages[messages.length - 1]`
    let last = index_get(messages, len_index(messages)?);
    // `lastMsg?.role === "user"`
    Ok(json!(js_strict_eq(
        last.and_then(|l| prop(l, "role")),
        &json!("user")
    )))
}

/// JS `.length` as a Value-ish: strings→unit count, arrays→len, objects→prop,
/// others→undefined. Returns the raw length *value* for truthiness check.
fn js_length(v: &Value) -> Option<Value> {
    match v {
        Value::String(_) => js_bridge::js::string_units(v).map(|u| json!(u.len())),
        Value::Array(a) => Some(json!(a.len())),
        Value::Object(_) => prop(v, "length").cloned(),
        _ => None,
    }
}

/// `messages.length - 1` as a usize index; NaN/negative → None (JS yields
/// `undefined` element → `lastMsg?.role` → undefined → false).
fn len_index(messages: &Value) -> Result<Option<usize>, String> {
    let Some(lv) = js_length(messages) else {
        return Ok(None);
    };
    let n = js_to_number(&lv);
    // JS `messages[length - 1]`: NaN, non-integer, or <0 indices are named
    // (absent) props → `undefined` element. length=0 was filtered earlier.
    if n.is_nan() || n < 1.0 || n.fract() != 0.0 {
        return Ok(None);
    }
    Ok(Some((n - 1.0) as usize))
}

fn js_to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}

/// `messages[i]` — arrays by index, strings by UTF-16 unit (as a 1-char
/// string), objects by property "i", others → undefined.
fn index_get(v: &Value, i: Option<usize>) -> Option<&Value> {
    let i = i?;
    match v {
        Value::Array(a) => a.get(i),
        Value::String(_) => {
            // Return a temporary — can't; handle via leaked? Use a different
            // approach: caller only reads `.role` off it, which is undefined
            // for a char anyway → return None is WRONG only if char had role.
            // A string char's `.role` is undefined → equivalent to absent.
            None
        }
        Value::Object(m) => m.get(&i.to_string()).filter(|x| !is_undef(x)),
        _ => None,
    }
}

/// `hasThinkingConfig(body)`.
pub fn has_thinking_config(body: Value) -> Result<Value, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "reasoning_effort"));
    }
    if is_undef(&body) {
        return Err(type_error_reading("undefined", "reasoning_effort"));
    }
    let re = prop(&body, "reasoning_effort");
    let thinking_type = prop(&body, "thinking").and_then(|t| prop(t, "type"));
    let hit = re.is_some_and(js_truthy) || js_strict_eq(thinking_type, &json!("enabled"));
    Ok(json!(hit))
}

/// `normalizeThinkingConfig(body)` → `{ edits, body }`.
/// `delete body.thinking` is the only mutation; `body` is the mutated clone.
pub fn normalize_thinking_config_edits(body: Value) -> Result<Value, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "messages"));
    }
    if is_undef(&body) {
        return Err(type_error_reading("undefined", "messages"));
    }
    // `body.messages?.[body.messages.length - 1]`
    let last_message = {
        let msgs = prop(&body, "messages");
        match msgs {
            Some(m) if !is_undef(m) => {
                // `body.messages.length` — evaluated only when messages non-nullish
                let idx = len_index(m)?;
                index_get(m, idx)
            }
            _ => None,
        }
    };
    let last_role_tool = last_message
        .and_then(|m| prop(m, "role"))
        .is_some_and(|r| js_str(r).as_deref() == Some("tool"));
    // `!isLastMessageFromUser(body) && lastMessage?.role !== "tool"`
    let is_last = is_last_message_from_user(body.clone())?;
    let is_last_bool = js_truthy(&is_last);
    let mut edits = Vec::new();
    let mut work = body.clone();
    if !is_last_bool && !last_role_tool {
        // `delete body.thinking`
        if let Value::Object(m) = &mut work {
            // JS delete removes own prop; key order of remaining preserved.
            let had = m.contains_key("thinking");
            if had {
                let mut nm = Map::with_capacity(m.len());
                for (k, v) in m.iter() {
                    if k != "thinking" {
                        nm.insert(k.clone(), v.clone());
                    }
                }
                *m = nm;
            }
        }
        edits.push(json!({ "op": "delete", "path": ["thinking"] }));
    }
    Ok(json!({ "edits": edits, "body": work }))
}

/// `getTargetFormat(provider, credentials)`.
pub fn get_target_format(provider: Value, credentials: Value) -> Result<Value, String> {
    let p_str = js_str(&provider);
    let is_openai_compat = p_str
        .as_deref()
        .is_some_and(|s| s.starts_with("openai-compatible-"));
    if is_openai_compat {
        let api = resolve_openai_compatible_api_type(provider.clone(), credentials)?;
        return Ok(json!(if js_str(&api).as_deref() == Some("responses") {
            "openai-responses"
        } else {
            "openai"
        }));
    }
    let is_anthropic_compat = p_str
        .as_deref()
        .is_some_and(|s| s.starts_with("anthropic-compatible-"));
    if is_anthropic_compat {
        return Ok(json!("claude"));
    }
    // `PROVIDERS[provider] || PROVIDERS.openai` → `.format || "openai"`
    let entry = providers_lookup(&provider).or_else(|| providers_get("openai").cloned());
    let fmt = entry.as_ref().and_then(|e| prop(e, "format"));
    match fmt {
        Some(f) if js_truthy(f) => Ok(f.clone()),
        _ => Ok(json!("openai")),
    }
}

/// `resolveTransport(provider, sourceFormat)` → transport object or null.
pub fn resolve_transport(provider: Value, source_format: Value) -> Result<Value, String> {
    let config = providers_lookup(&provider);
    let transports = config.as_ref().and_then(|c| prop(c, "transports"));
    let Some(Value::Array(ts)) = transports else {
        return Ok(Value::Null);
    };
    if ts.is_empty() {
        return Ok(Value::Null);
    }
    for t in ts {
        if t.is_null() {
            return Err(type_error_reading("null", "format"));
        }
        if is_undef(t) {
            return Err(type_error_reading("undefined", "format"));
        }
        if js_strict_eq(prop(t, "format"), &source_format) {
            return Ok(t.clone());
        }
    }
    Ok(Value::Null)
}
