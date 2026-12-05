//! Provider-service helpers — real-Rust port of 9router
//! `open-sse/services/provider.js`, migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the preserved original is
//! the JS adapter at `js/9router/open-sse/services/provider.js` (itself
//! a thin wrapper over this crate's `index.cjs` during the transition).
//!
//! The `PROVIDERS` registry is embedded as `providers.json` (snapshot of
//! `open-sse/providers/index.js` at port time — regenerate with
//! `gen-providers-json.mjs` when the registry changes).
//!
//! Exports:
//! - [`resolve_openai_compatible_api_type`] — `"chat"`/`"responses"` for
//!   `openai-compatible-*` nodes (stored `apiType` authoritative, node-id
//!   substring fallback).
//! - [`detect_format`] — request-body format sniffing
//!   (`openai`/`openai-responses`/`claude`/`gemini`/`antigravity`).
//! - [`is_last_message_from_user`], [`has_thinking_config`],
//!   [`normalize_thinking_config`].
//! - [`get_target_format`], [`resolve_transport`].
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (950 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`) are a rust-anything transport
//!   artifact; the typed API treats them as ordinary objects. Recorded
//!   cases containing markers are skipped and counted.
//! - **`undefined` bodies.** JS throws `TypeError: Cannot read
//!   properties of undefined (…)` for `undefined` arguments; `&Value`
//!   cannot express `undefined` — only `null` reproduces a throw.
//! - **`normalize_thinking_config` returns the updated body** instead of
//!   `{edits, body}` + in-place mutation: the only possible edit is the
//!   `thinking` delete, already applied to the returned clone.
//! - **`resolve_transport`** returns `Option<Value>` (`None` = JS
//!   `null`); transport entries are arbitrary registry JSON.
//! - **Strict equality** on objects/arrays uses reference identity;
//!   distinct-but-equal JSON values compare unequal, matching JS `===`.
//! - **`PROVIDERS[key]`** reads own properties only; JS prototype-member
//!   keys (`"__proto__"`, `"constructor"`, …) yield inherited members
//!   that coincidentally produce the same outcomes as absent keys
//!   (`format`/`transports` reads → `undefined`).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/services/provider.js` keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::{Map, Value, json};
use std::sync::LazyLock;

// ---- JS-semantics helpers (plain JSON only) --------------------------------

/// JS truthiness for plain JSON values.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Property read: objects only.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `String(v)` for object-key coercion (`PROVIDERS[v]`), plain JSON.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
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

/// String value of a plain-JSON string (the only string-like type in
/// the typed domain).
fn js_str(v: &Value) -> Option<&str> {
    match v {
        Value::String(s) => Some(s.as_str()),
        _ => None,
    }
}

/// JS strict equality `===` on plain JSON: same-type primitives compare
/// by value; objects/arrays compare by reference identity (`std::ptr`),
/// matching JS semantics for distinct JSON subtrees.
fn strict_eq_val(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => {
            x.as_f64() == y.as_f64()
        }
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Array(_), _) | (Value::Object(_), _) => std::ptr::eq(a, b),
        _ => false,
    }
}

/// `prop(v,key) === b` where an absent property models JS `undefined`
/// (never `===` a defined value).
fn js_strict_eq(a: Option<&Value>, b: &Value) -> bool {
    a.is_some_and(|x| strict_eq_val(x, b))
}

fn type_error_reading(recv: &str, key: &str) -> String {
    format!("TypeError: Cannot read properties of {recv} (reading '{key}')")
}

fn type_error_not_fn(recv: &str) -> String {
    format!("TypeError: {recv} is not a function")
}

// ---- embedded PROVIDERS -----------------------------------------------------

static PROVIDERS: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../providers.json")).expect("providers.json"));

/// `PROVIDERS[key]` — own properties only (see crate docs for the
/// prototype-member note).
fn providers_get(key: &str) -> Option<&Value> {
    PROVIDERS.get(key).filter(|v| !v.is_null())
}

fn providers_lookup(v: &Value) -> Option<Value> {
    providers_get(&js_to_string(v)).cloned()
}

// ---- exports -----------------------------------------------------------------

/// The API type of an `openai-compatible-*` node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiType {
    /// `"chat"` — Chat Completions upstream.
    Chat,
    /// `"responses"` — Responses API upstream.
    Responses,
}

impl ApiType {
    /// The JS string value (`"chat"` / `"responses"`).
    pub fn as_str(self) -> &'static str {
        match self {
            ApiType::Chat => "chat",
            ApiType::Responses => "responses",
        }
    }
}

/// `resolveOpenAICompatibleApiType(provider, credentials)`.
///
/// The stored `credentials.providerSpecificData.apiType` (`"chat"` /
/// `"responses"`, strict string) is authoritative; otherwise a provider
/// string containing `"responses"` selects [`ApiType::Responses`].
/// Everything else is [`ApiType::Chat`].
pub fn resolve_openai_compatible_api_type(
    provider: &Value,
    credentials: &Value,
) -> Result<ApiType, String> {
    // `credentials?.providerSpecificData?.apiType`
    let stored = prop(credentials, "providerSpecificData")
        .and_then(|psd| prop(psd, "apiType"));
    if let Some(s) = stored
        && let Value::String(s) = s
        && (s == "chat" || s == "responses")
    {
        return Ok(if s == "responses" {
            ApiType::Responses
        } else {
            ApiType::Chat
        });
    }
    // `typeof provider === "string" && provider.includes("responses")`
    if let Some(p) = js_str(provider)
        && p.contains("responses")
    {
        return Ok(ApiType::Responses);
    }
    Ok(ApiType::Chat)
}

/// `detectFormat(body)` — sniff the client request format.
///
/// `body` must be a plain JSON object; `null` reproduces the JS
/// `TypeError` (see crate docs for the `undefined` divergence).
pub fn detect_format(body: &Value) -> Result<String, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "input"));
    }

    // `body.input && (Array.isArray || typeof string) && !body.messages`
    if let Some(inp) = prop(body, "input")
        && js_truthy(inp)
        && (inp.is_array() || js_str(inp).is_some())
        && !prop(body, "messages").is_some_and(js_truthy)
    {
        return Ok("openai-responses".to_string());
    }

    // `body.request?.contents && body.userAgent === "antigravity"`
    if let Some(rc) = prop(body, "request").and_then(|r| prop(r, "contents"))
        && js_truthy(rc)
        && js_strict_eq(prop(body, "userAgent"), &json!("antigravity"))
    {
        return Ok("antigravity".to_string());
    }

    // `body.contents && Array.isArray(body.contents)`
    if let Some(c) = prop(body, "contents")
        && js_truthy(c)
        && c.is_array()
    {
        return Ok("gemini".to_string());
    }

    // OpenAI-specific indicators — mixed truthy / !==undefined checks.
    let openai_indicators = [
        ("stream_options", true),
        ("response_format", true),
        ("logprobs", false),
        ("top_logprobs", false),
        ("n", false),
        ("presence_penalty", false),
        ("frequency_penalty", false),
        ("logit_bias", true),
        ("user", true),
    ];
    for (key, truthy_check) in openai_indicators {
        let v = prop(body, key);
        let hit = if truthy_check {
            v.is_some_and(js_truthy)
        } else {
            v.is_some()
        };
        if hit {
            return Ok("openai".to_string());
        }
    }

    // Claude block.
    if let Some(m) = prop(body, "messages")
        && js_truthy(m)
        && let Value::Array(arr) = m
    {
        let first = arr.first();
        if let Some(fc) = first.and_then(|f| prop(f, "content"))
            && js_truthy(fc)
            && let Value::Array(content) = fc
        {
            let fc_type = content.first().and_then(|c| prop(c, "type"));
            if js_strict_eq(fc_type, &json!("text")) && !model_includes_slash(body)? {
                if prop(body, "system").is_some_and(js_truthy)
                    || prop(body, "anthropic_version").is_some_and(js_truthy)
                {
                    return Ok("claude".to_string());
                }
                // Three eager `.some()` passes — each stops at first
                // match, each throws on a null element it reaches.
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
                    return Ok("claude".to_string());
                }
                if has_openai_image {
                    return Ok("openai".to_string());
                }
                if has_claude_tool {
                    return Ok("claude".to_string());
                }
            }
        }
        // `body.system !== undefined || body.anthropic_version` (truthy)
        if prop(body, "system").is_some()
            || prop(body, "anthropic_version").is_some_and(js_truthy)
        {
            return Ok("claude".to_string());
        }
    }

    Ok("openai".to_string())
}

/// `arr.some(pred)` with `c.type` throwing on null elements (V8 message).
fn some_pass(arr: &[Value], pred: impl Fn(&Value) -> bool) -> Result<bool, String> {
    for c in arr {
        if c.is_null() {
            return Err(type_error_reading("null", "type"));
        }
        if pred(c) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `body.model?.includes("/")` — absent/`null` → false; strings search;
/// arrays use `Array.prototype.includes`; other values throw
/// `includes is not a function`.
fn model_includes_slash(body: &Value) -> Result<bool, String> {
    let Some(model) = prop(body, "model") else {
        return Ok(false);
    };
    if model.is_null() {
        return Ok(false);
    }
    if let Value::String(s) = model {
        return Ok(s.contains('/'));
    }
    if let Value::Array(a) = model {
        // Array.prototype.includes — SameValueZero vs "/"
        return Ok(a.iter().any(|x| matches!(x, Value::String(s) if s == "/")));
    }
    // V8 reports the optional-chain call site verbatim.
    Err(type_error_not_fn("body.model?.includes"))
}

/// `isLastMessageFromUser(body)`.
pub fn is_last_message_from_user(body: &Value) -> Result<bool, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "messages"));
    }
    // `body.messages || body.contents`
    let messages = {
        let m = prop(body, "messages");
        match m {
            Some(v) if js_truthy(v) => v,
            _ => match prop(body, "contents") {
                Some(v) => v,
                None => &Value::Null,
            },
        }
    };
    // `!messages?.length` — length read on any value
    let len = js_length(messages);
    if !len.as_ref().is_some_and(js_truthy) {
        return Ok(true);
    }
    // `messages[messages.length - 1]`
    let last = index_get(messages, len_index(messages)?);
    // `lastMsg?.role === "user"`
    Ok(js_strict_eq(
        last.and_then(|l| prop(l, "role")),
        &json!("user"),
    ))
}

/// JS `.length` as a Value-ish: strings→UTF-16 unit count, arrays→len,
/// objects→`length` property, others→`None` (JS `undefined`).
fn js_length(v: &Value) -> Option<Value> {
    match v {
        Value::String(s) => Some(json!(s.encode_utf16().count())),
        Value::Array(a) => Some(json!(a.len())),
        Value::Object(m) => m.get("length").cloned(),
        _ => None,
    }
}

/// `messages.length - 1` as a usize index; NaN/negative/non-integer →
/// `None` (JS yields an absent element → `lastMsg?.role` → false).
fn len_index(messages: &Value) -> Result<Option<usize>, String> {
    let Some(lv) = js_length(messages) else {
        return Ok(None);
    };
    let n = js_to_number(&lv);
    if n.is_nan() || n < 1.0 || n.fract() != 0.0 {
        return Ok(None);
    }
    Ok(Some((n - 1.0) as usize))
}

/// JS `Number(v)` approximation shared with the scaffold port: null→0,
/// bool→0/1, number→f64, trimmed string→parse, else NaN.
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

/// `messages[i]` — arrays by index, objects by property `"i"`, others →
/// absent (a string element's `.role` is `undefined` anyway).
fn index_get<'a>(v: &'a Value, i: Option<usize>) -> Option<&'a Value> {
    let i = i?;
    match v {
        Value::Array(a) => a.get(i),
        Value::Object(m) => m.get(&i.to_string()),
        _ => None,
    }
}

/// `hasThinkingConfig(body)`.
pub fn has_thinking_config(body: &Value) -> Result<bool, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "reasoning_effort"));
    }
    let re = prop(body, "reasoning_effort");
    let thinking_type = prop(body, "thinking").and_then(|t| prop(t, "type"));
    Ok(re.is_some_and(js_truthy) || js_strict_eq(thinking_type, &json!("enabled")))
}

/// `normalizeThinkingConfig(body)` — returns the body with `thinking`
/// deleted when the last message is neither from the user nor a tool
/// result. (The JS original mutates `body` in place; see crate docs.)
pub fn normalize_thinking_config(body: &Value) -> Result<Value, String> {
    if body.is_null() {
        return Err(type_error_reading("null", "messages"));
    }
    // `body.messages?.[body.messages.length - 1]` — `messages` only,
    // no `contents` fallback (unlike `is_last_message_from_user`).
    let last_message = {
        let msgs = prop(body, "messages");
        match msgs {
            Some(m) => {
                let idx = len_index(m)?;
                index_get(m, idx)
            }
            None => None,
        }
    };
    let last_role_tool = last_message
        .and_then(|m| prop(m, "role"))
        .is_some_and(|r| js_str(r) == Some("tool"));
    // `!isLastMessageFromUser(body) && lastMessage?.role !== "tool"`
    let is_last = is_last_message_from_user(body)?;
    let mut work = body.clone();
    if !is_last && !last_role_tool {
        // `delete body.thinking` — rebuild preserving key order.
        if let Value::Object(m) = &mut work {
            if m.contains_key("thinking") {
                let mut nm = Map::with_capacity(m.len());
                for (k, v) in m.iter() {
                    if k != "thinking" {
                        nm.insert(k.clone(), v.clone());
                    }
                }
                *m = nm;
            }
        }
    }
    Ok(work)
}

/// `getTargetFormat(provider, credentials)` — the wire format id for a
/// provider (`"openai"`, `"claude"`, `"openai-responses"`, …).
pub fn get_target_format(provider: &Value, credentials: &Value) -> Result<String, String> {
    let p_str = js_str(provider);
    let is_openai_compat = p_str.is_some_and(|s| s.starts_with("openai-compatible-"));
    if is_openai_compat {
        let api = resolve_openai_compatible_api_type(provider, credentials)?;
        return Ok(if api == ApiType::Responses {
            "openai-responses".to_string()
        } else {
            "openai".to_string()
        });
    }
    let is_anthropic_compat = p_str.is_some_and(|s| s.starts_with("anthropic-compatible-"));
    if is_anthropic_compat {
        return Ok("claude".to_string());
    }
    // `PROVIDERS[provider] || PROVIDERS.openai` → `.format || "openai"`
    let entry = providers_lookup(provider).or_else(|| providers_get("openai").cloned());
    let fmt = entry.as_ref().and_then(|e| prop(e, "format"));
    match fmt {
        Some(f) if js_truthy(f) => Ok(js_to_string(f)),
        _ => Ok("openai".to_string()),
    }
}

/// `resolveTransport(provider, sourceFormat)` — the provider's transport
/// entry matching `source_format`, or `None` (JS `null`).
pub fn resolve_transport(provider: &Value, source_format: &Value) -> Result<Option<Value>, String> {
    let config = providers_lookup(provider);
    let transports = config.as_ref().and_then(|c| prop(c, "transports"));
    let Some(Value::Array(ts)) = transports else {
        return Ok(None);
    };
    if ts.is_empty() {
        return Ok(None);
    }
    for t in ts {
        if t.is_null() {
            return Err(type_error_reading("null", "format"));
        }
        if js_strict_eq(prop(t, "format"), source_format) {
            return Ok(Some(t.clone()));
        }
    }
    Ok(None)
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
