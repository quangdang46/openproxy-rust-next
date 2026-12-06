//! The Rust port of `open-sse/handlers/embeddingProviders/`.
//!
//! `bearerAuth` (`_base.js`) and `getEmbeddingAdapter` (`index.js`) are ported.
//! `MissingBaseUrlError` stays in JS (`js_only` — class extending Error).
//!
//! Adapter objects carry function properties, which cannot cross the JSON
//! wire as callable values; the recorder serializes them as
//! `{"$function": "<name>"}` markers, so the port returns the same marker
//! shape. Every adapter exposes the same four method names, so the wire
//! cannot distinguish e.g. the openai adapter from the gemini adapter — the
//! dispatch table is documented in `own_adapter`.
//! The adapter *methods* themselves depend on `PROVIDER_MEDIA`,
//! `GITHUB_COPILOT` constants and `resolveOllamaLocalHost` — module state
//! owned by other units — and stay in JS for now.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

// ---- JS value helpers --------------------------------------------------------

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// JS truthiness (`ToBoolean`).
fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(_) => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        Value::Array(_) => true,
        Value::Object(o) => {
            if let Some(x) = o.get("$num") {
                return match x.as_str() {
                    Some("NaN") | Some("-0") => false,
                    Some("Infinity") | Some("-Infinity") => true,
                    _ => true,
                };
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            true
        }
    }
}

/// `ToString` for the template-literal / concatenation context: primitives,
/// arrays (join with `,`, null/undefined elements → empty) and plain objects
/// (`"[object Object]"`). String values may arrive as `{"$utf16": [...]}`.
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".into();
    }
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                js_bridge::js::number_to_string(f)
            } else {
                "NaN".into()
            }
        }
        Value::String(_) => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                if item.is_null() || is_undef(item) {
                    String::new()
                } else {
                    js_to_string(item)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            // Wire markers that stand in for primitives.
            if o.len() == 1 {
                if let Some(x) = o.get("$num") {
                    return match x.as_str() {
                        Some("NaN") => "NaN".into(),
                        Some("Infinity") => "Infinity".into(),
                        Some("-Infinity") => "-Infinity".into(),
                        Some("-0") => "0".into(),
                        _ => x.as_str().unwrap_or("").to_string(),
                    };
                }
                if o.contains_key("$bigint") {
                    return o["$bigint"].as_str().unwrap_or("").to_string();
                }
                if let Some(u) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&u);
                }
            }
            "[object Object]".into() // recorded-literal: V8 Object.prototype.toString output for plain objects — engine constant
        }
    }
}

/// Read an own data property off a plain JSON object; absent → `undefined`.
fn own_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

/// `ToPropertyKey(provider)` for the `ADAPTERS[provider]` lookup. String
/// (incl. `$utf16` markers) stays a string; everything else becomes its
/// `ToString` form — arrays join with `,`, plain objects give
/// `"[object Object]"`, numbers use JS number formatting.
fn to_property_key(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".into();
    }
    match v {
        Value::String(_) => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        Value::Object(o) if o.len() == 1 && o.contains_key("$utf16") => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        _ => js_to_string(v),
    }
}

/// `open-sse/handlers/embeddingProviders/index.js:11-19` — the OPENAI_COMPAT_PROVIDERS
/// list, each mapped to `createOpenAIEmbeddingAdapter(id)`.
const OPENAI_COMPAT_PROVIDERS: &[&str] = &[
    "openai",
    "openrouter",
    "mistral",
    "voyage-ai",
    "fireworks",
    "together",
    "nebius",
    "nvidia",
    "jina-ai",
    "vercel-ai-gateway",
];

/// `ADAPTERS[provider]` own-property lookup: true for the 15 own keys
/// (10 openai-compat ids + gemini/google_ai_studio/github/selfhosted-embedding/
/// ollama-local). Which adapter each key maps to is documented at the top of
/// this file; on the wire all adapters serialize identically.
fn own_adapter(key: &str) -> bool {
    OPENAI_COMPAT_PROVIDERS.contains(&key)
        || matches!(
            key,
            "gemini" | "google_ai_studio" | "github" | "selfhosted-embedding" | "ollama-local"
        )
}

/// `Object.prototype` members reachable through `ADAPTERS[provider]` when the
/// key is not an own property, as `key=recorded-$function-name` pairs.
/// `constructor` resolves to the `Object` function itself (recorded name
/// `"Object"`); `__proto__` resolves to `Object.prototype` → `{}`.
// V8 `Object.prototype` member names and their recorded `$function` names —
// engine constants the JS engine provides; the source never spells them out.
const OBJ_PROTO_MEMBERS: &str = "constructor=Object,toString=toString,toLocaleString=toLocaleString,valueOf=valueOf,hasOwnProperty=hasOwnProperty,isPrototypeOf=isPrototypeOf,propertyIsEnumerable=propertyIsEnumerable,__defineGetter__=__defineGetter__,__defineSetter__=__defineSetter__,__lookupGetter__=__lookupGetter__,__lookupSetter__=__lookupSetter__";

fn proto_member(key: &str) -> Option<&'static str> {
    // `v` borrows from the 'static const, so the returned &str is 'static.
    OBJ_PROTO_MEMBERS.split(',').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then_some(v)
    })
}

/// The recorded wire shape of an adapter object: four arrow-function
/// properties serialize as `$function` markers in declaration order.
fn adapter_value() -> Value {
    let mut o = Map::new();
    for name in ["buildUrl", "buildHeaders", "buildBody", "normalize"] {
        o.insert(name.to_string(), json!({ "$function": name }));
    }
    Value::Object(o)
}

/// `String.prototype.startsWith(prefix)` on UTF-16 units. The prefixes are
/// pure ASCII, so a lossy UTF-8 comparison is equivalent (any non-ASCII unit
/// breaks the match either way).
fn starts_with_ascii(units: &[u16], prefix: &str) -> bool {
    let p: Vec<u16> = prefix.encode_utf16().collect();
    units.len() >= p.len() && units[..p.len()] == p[..]
}

/// Port of `bearerAuth` (`open-sse/handlers/embeddingProviders/_base.js:2`).
///
/// `return { "Authorization": `Bearer ${creds.apiKey || creds.accessToken}` }`
/// `null`/`undefined` creds throw the V8 TypeError; primitives box to
/// `undefined` properties → `"Bearer undefined"`.
pub fn bearer_auth(creds: serde_json::Value) -> Result<serde_json::Value, String> {
    if creds.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'apiKey')".into());
    }
    if is_undef(&creds) {
        return Err("TypeError: Cannot read properties of undefined (reading 'apiKey')".into());
    }
    // Property access boxes primitives: only plain objects can carry own
    // `apiKey`/`accessToken` data properties; everything else reads
    // `undefined` (absent → `undefined`, distinct from a real `null` prop).
    let (api_key, access_token) = match &creds {
        Value::Object(_) => (
            own_prop(&creds, "apiKey")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined),
            own_prop(&creds, "accessToken")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined),
        ),
        _ => (js_bridge::js::undefined(), js_bridge::js::undefined()),
    };
    // `a || b`: falsy apiKey falls through to accessToken (returned verbatim,
    // even when falsy — `{apiKey:0, accessToken:null}` → "Bearer null").
    let chosen = if js_truthy(&api_key) {
        api_key
    } else {
        access_token
    };
    let s = js_to_string(&chosen);
    Ok(json!({ "Authorization": format!("Bearer {s}") }))
}

/// Port of `getEmbeddingAdapter` (`open-sse/handlers/embeddingProviders/index.js:29`).
pub fn get_embedding_adapter(provider: serde_json::Value) -> Result<serde_json::Value, String> {
    // `ADAPTERS[provider]` — ToPropertyKey + own/proto lookup.
    let key = to_property_key(&provider);
    if own_adapter(&key) {
        return Ok(adapter_value());
    }
    if key == "__proto__" {
        // `ADAPTERS["__proto__"]` → Object.prototype → serializes `{}`.
        return Ok(json!({}));
    }
    if let Some(name) = proto_member(&key) {
        return Ok(json!({ "$function": name }));
    }
    // `provider?.startsWith?.("openai-compatible-") || provider?.startsWith?.("custom-embedding-")`
    // Only string primitives have a callable `startsWith`; on any other value
    // the optional call short-circuits to `undefined` — UNLESS the value is an
    // object carrying a non-nullish non-callable `startsWith`, which throws
    // `provider?.startsWith is not a function`.
    let is_string = matches!(&provider, Value::String(_))
        || matches!(&provider, Value::Object(o) if o.len() == 1 && o.contains_key("$utf16"));
    if !is_string {
        let bad_starts_with = matches!(&provider, Value::Object(_))
            && own_prop(&provider, "startsWith").is_some_and(|sw| !sw.is_null() && !is_undef(sw));
        if bad_starts_with {
            return Err("TypeError: provider?.startsWith is not a function".into());
        }
        return Ok(Value::Null);
    }
    let units = js_bridge::js::string_units(&provider).unwrap_or_default();
    if starts_with_ascii(&units, "openai-compatible-")
        || starts_with_ascii(&units, "custom-embedding-")
    {
        return Ok(adapter_value());
    }
    Ok(Value::Null)
}
