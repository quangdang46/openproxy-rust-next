//! Port of the pure synchronous exports of
//! `open-sse/services/tokenRefresh.js`:
//! `isUnrecoverableRefreshError`, `getRefreshLeadMs`, `parseVertexSaJson`
//! (shape check — `JSON.parse` stays JS-side in `index.cjs` for exact V8
//! parse semantics), `formatProviderCredentials`.
//!
//! Everything else stays JS-side: all `refresh*Token` provider calls,
//! `refreshVertexToken` (jose + fetch + Map cache), `getAccessToken`,
//! `refreshTokenByProvider`, `getAllAccessTokens`, `refreshWithRetry`
//! (async/callback/setTimeout bound), and the re-exported provider fns.

use serde_json::{Map, Value};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS `typeof` for the marker-carrying wire values.
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if marker(v, "$undefined").is_some() {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

/// JS truthiness for wire values (marker-aware).
fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match js_typeof(v) {
        "undefined" => false,
        "object" => !v.is_null(),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js_bridge::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

/// JS null/undefined.
fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
}

/// `obj.key` read that never throws: nullish/primitive → miss (JS boxes
/// primitives). Fixed field names never collide with `Object.prototype`
/// members, so own-key lookup is sufficient.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// `String(v)` / `ToPropertyKey(v)` — enough fidelity for the coercions
/// this module performs (provider keys, table lookups).
fn js_to_string(v: &Value) -> String {
    match js_typeof(v) {
        "undefined" => "undefined".into(),
        "object" => {
            if v.is_null() {
                "null".into()
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if marker(v, "$date").is_some() {
                // Date#toString is locale/TZ dependent; approximation
                // documented (same convention as other crates).
                "Invalid Date".into()
            } else if marker(v, "$map").is_some() {
                "[object Map]".into()
            } else if marker(v, "$set").is_some() {
                "[object Set]".into()
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .unwrap_or_default()
                    .to_string()
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                let bytes = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                bytes
                    .iter()
                    .map(|b| {
                        js_bridge::js::as_number(b)
                            .map(|n| {
                                if !n.is_finite() {
                                    0
                                } else {
                                    n.trunc().rem_euclid(256.0) as u8
                                }
                            })
                            .unwrap_or(0)
                            .to_string()
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            } else {
                match v {
                    Value::Array(items) => items
                        .iter()
                        .map(|x| {
                            if is_nullish(x) {
                                String::new()
                            } else {
                                js_to_string(x)
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(","),
                    Value::Object(_) => "[object Object]".into(),
                    _ => unreachable!(),
                }
            }
        }
        "number" => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN)),
        "boolean" => matches!(v, Value::Bool(true)).to_string(),
        "string" => String::from_utf16_lossy(&js_bridge::js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .to_string(),
        _ => unreachable!(),
    }
}

/// UTF-16-unit equality against an ASCII literal (JS `===` on strings).
fn units_is(u: &[u16], s: &str) -> bool {
    u.len() == s.len() && u.iter().copied().eq(s.encode_utf16())
}

/// `v === "literal"` for string literals (unit-faithful for `$utf16`).
fn is_str(v: &Value, s: &str) -> bool {
    js_bridge::js::string_units(v).is_some_and(|u| units_is(&u, s))
}

/// `v === "literal"` strict equality for the `error` field checks —
/// non-strings never match.
fn strict_str_eq(v: &Value, s: &str) -> bool {
    js_typeof(v) == "string" && is_str(v, s)
}

// ---- config snapshots ---------------------------------------------------------

/// Own enumerable keys of `PROVIDERS` (`open-sse/config/providers.js`),
/// snapshot at port time. `PROVIDERS[k]` is also truthy for `Object.prototype`
/// member names (`constructor`, `__proto__`, …) via the prototype chain.
const PROVIDERS_OWN: &[&str] = &[
    "agnes",
    "alicode",
    "alicode-intl",
    "alims-intl",
    "alitp-intl",
    "anthropic",
    "antigravity",
    "api-airforce",
    "assemblyai",
    "atria",
    "azure",
    "baidu",
    "bai",
    "bazaarlink",
    "bedrock",
    "bedrock-xai",
    "blackbox",
    "bluesminds",
    "byteplus",
    "cerebras",
    "chatgpt-web",
    "chutes",
    "claude",
    "cline",
    "clinepass",
    "cloudflare-ai",
    "codebuddy-cn",
    "codebuddy-intl",
    "codex",
    "cohere",
    "commandcode",
    "cursor",
    "dahl",
    "deepgram",
    "deepseek",
    "deepseek-web",
    "featherless",
    "fireworks",
    "gemini",
    "gemini-cli",
    "gemini-web",
    "github",
    "gitlab",
    "glm",
    "glm-cn",
    "grok-cli",
    "grok-web",
    "groq",
    "hyperbolic",
    "iflow",
    "kilo-gateway",
    "kilocode",
    "kimchi",
    "kimi",
    "kiro",
    "llm7",
    "mimo-free",
    "minimax",
    "minimax-cn",
    "minimax-code",
    "minimax-code-global",
    "mistral",
    "mmf",
    "morph",
    "muse",
    "muse-web",
    "nanobanana",
    "nebius",
    "nous",
    "nvidia",
    "ollama",
    "ollama-local",
    "openai",
    "opencode",
    "opencode-go",
    "opencode-zen",
    "openrouter",
    "perplexity",
    "perplexity-agent",
    "perplexity-web",
    "poolside",
    "qoder",
    "qoder-cn",
    "runcrate",
    "sambanova",
    "sensenova",
    "sensenova-intl",
    "siliconflow",
    "synthetic",
    "tencent",
    "together",
    "tokenharbor",
    "tokenrouter",
    "uc-web",
    "venice",
    "vercel-ai-gateway",
    "vertex",
    "vertex-partner",
    "volcengine-ark",
    "xai",
    "xiaomi-mimo",
    "xiaomi-tokenplan",
    "zed",
];

/// `REFRESH_LEAD_MS` (`Object.fromEntries` over `PROVIDER_OAUTH` entries with
/// `refreshLeadMs`) — snapshot at port time.
const REFRESH_LEAD_MS: &[(&str, f64)] = &[
    ("antigravity", 300000.0),
    ("claude", 14400000.0),
    ("codex", 600000.0),
    ("grok-cli", 300000.0),
    ("iflow", 86400000.0),
    ("kimi", 300000.0),
    ("minimax-code", 600000.0),
    ("minimax-code-global", 600000.0),
];

/// Own property names of `Object.prototype` — `TABLE[name]` resolves to a
/// truthy inherited member for plain-object tables.
const OBJECT_PROTO_MEMBERS: &[&str] = &[
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
    "__proto__",
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
];

/// `PROVIDERS[provider]` truthiness: own key OR inherited
/// `Object.prototype` member (all of which are truthy).
fn providers_truthy(key: &str) -> bool {
    PROVIDERS_OWN.contains(&key) || OBJECT_PROTO_MEMBERS.contains(&key)
}

// ---- isUnrecoverableRefreshError ----------------------------------------------

/// `isUnrecoverableRefreshError(result)` — note the `&&` chain returns the
/// falsy input itself (0, "", null, false, NaN), not `false`.
pub fn is_unrecoverable_refresh_error(result: Value) -> Result<Value, String> {
    if !js_truthy(&result) {
        return Ok(result);
    }
    if js_typeof(&result) != "object" {
        return Ok(Value::Bool(false));
    }
    let hit = safe_prop(&result, "error").is_some_and(|e| {
        [
            "unrecoverable_refresh_error",
            "refresh_token_reused",
            "invalid_request",
            "invalid_grant",
        ]
        .iter()
        .any(|s| strict_str_eq(e, s))
    });
    Ok(Value::Bool(hit))
}

// ---- getRefreshLeadMs -----------------------------------------------------------

/// `REFRESH_LEAD_MS[key]`: own entry → number; `Object.prototype` member →
/// the inherited value, emitted as `$aliasproto` so `index.cjs` revives the
/// real member (function / `Object.prototype` itself).
fn refresh_lead_lookup(key: &str) -> Option<Value> {
    for (id, ms) in REFRESH_LEAD_MS {
        if *id == key {
            return Some(js_bridge::js::number(*ms));
        }
    }
    if OBJECT_PROTO_MEMBERS.contains(&key) {
        return Some(serde_json::json!({ "$aliasproto": key }));
    }
    None
}

/// `getRefreshLeadMs(provider)` — `TOKEN_EXPIRY_BUFFER_MS` = 300000.
pub fn get_refresh_lead_ms(provider: Value) -> Result<Value, String> {
    let key = js_to_string(&provider);
    if let Some(v) = refresh_lead_lookup(&key) {
        return Ok(v);
    }
    // Legacy id after kimi-coding → kimi merge.
    if is_str(&provider, "kimi-coding")
        && let Some(v) = refresh_lead_lookup("kimi")
    {
        return Ok(v);
    }
    Ok(js_bridge::js::number(300000.0))
}

// ---- parseVertexSaJson ------------------------------------------------------------

/// Shape check half of `parseVertexSaJson(apiKey)`. `index.cjs` performs the
/// `typeof` guard and `JSON.parse` (exact V8 parse semantics, incl. lone
/// `\uXXXX` surrogates and f64-overflow literals) and hands the parsed value
/// here; this fn returns it unchanged when it is a service-account JSON.
pub fn parse_vertex_sa_json_value(parsed: Value) -> Result<Value, String> {
    // `parsed.type` on null throws inside the JS try → caught → null.
    if is_nullish(&parsed) {
        return Ok(Value::Null);
    }
    let is_sa = safe_prop(&parsed, "type")
        .and_then(js_bridge::js::string_units)
        .is_some_and(|u| units_is(&u, "service_account"));
    if !is_sa {
        return Ok(Value::Null);
    }
    for field in ["client_email", "private_key", "project_id"] {
        if !safe_prop(&parsed, field).is_some_and(js_truthy) {
            return Ok(Value::Null);
        }
    }
    Ok(parsed)
}

// ---- formatProviderCredentials ------------------------------------------------------

/// `credentials.key` — throws the V8 TypeError on nullish receivers; the
/// first field read per switch case determines the reported key name.
fn prop_or_throw<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if v.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    if is_undef(v) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ));
    }
    Ok(safe_prop(v, key))
}

fn field(v: &Value, key: &str) -> Result<Value, String> {
    Ok(prop_or_throw(v, key)?
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined))
}

/// `formatProviderCredentials(provider, credentials)` — the `log?.warn?.`
/// call for unknown providers stays in the JS adapter (returns `null` here).
pub fn format_provider_credentials(provider: Value, credentials: Value) -> Result<Value, String> {
    let key = js_to_string(&provider);
    if !providers_truthy(&key) {
        return Ok(Value::Null);
    }

    // `switch (provider)` — strict ===, so only real strings match.
    enum Shape {
        Gemini,
        Pair,
        AccessRefreshProject,
        Default,
    }
    let shape = if is_str(&provider, "gemini") {
        Shape::Gemini
    } else if is_str(&provider, "claude")
        || ["codex", "iflow", "openai", "openrouter", "xai", "grok-cli"]
            .iter()
            .any(|s| is_str(&provider, s))
    {
        Shape::Pair
    } else if ["antigravity", "gemini-cli"]
        .iter()
        .any(|s| is_str(&provider, s))
    {
        Shape::AccessRefreshProject
    } else {
        Shape::Default
    };

    let mut out = Map::new();
    match shape {
        Shape::Gemini => {
            out.insert("apiKey".into(), field(&credentials, "apiKey")?);
            out.insert("accessToken".into(), field(&credentials, "accessToken")?);
            out.insert("projectId".into(), field(&credentials, "projectId")?);
        }
        Shape::Pair => {
            out.insert("apiKey".into(), field(&credentials, "apiKey")?);
            out.insert("accessToken".into(), field(&credentials, "accessToken")?);
        }
        Shape::AccessRefreshProject => {
            out.insert("accessToken".into(), field(&credentials, "accessToken")?);
            out.insert("refreshToken".into(), field(&credentials, "refreshToken")?);
            out.insert("projectId".into(), field(&credentials, "projectId")?);
        }
        Shape::Default => {
            out.insert("apiKey".into(), field(&credentials, "apiKey")?);
            out.insert("accessToken".into(), field(&credentials, "accessToken")?);
            out.insert("refreshToken".into(), field(&credentials, "refreshToken")?);
        }
    }
    Ok(Value::Object(out))
}
