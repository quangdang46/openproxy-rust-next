//! The Rust port of `src/shared/constants/`.
//!
//! Pure helpers only. The module's exported *data* (COLORS, CLI_TOOLS,
//! MITM_TOOLS, SKILLS, provider maps derived from the open-sse registry, …)
//! is assembled at import time and stays JS-side — it is not function
//! exports, so the bridge never listed it.
//!
//! `js_only` (closes over `AI_PROVIDERS` / `PROVIDER_MODELS`, both derived
//! from `open-sse/providers/registry` + `open-sse/config/providerModels.js`
//! at module load — data this crate does not own):
//! `isValidModel`, `getProviderByAlias`, `resolveProviderId`,
//! `getProviderAlias`, `getProvidersByKind`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

// ─── JS-semantics helpers (local; the scaffold js.rs covers JSON/number only)

/// `v == null`: JS null or the `$undefined` wire marker.
fn is_nullish(v: &Value) -> bool {
    v.is_null() || js_bridge::js::is_undefined(v)
}

/// A JS string carried by the wire: plain `Value::String` or `$utf16` marker.
fn as_js_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        _ => js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u)),
    }
}

/// `typeof v === "string"` on the wire (plain or `$utf16` marked).
fn is_js_string(v: &Value) -> bool {
    js_bridge::js::string_units(v).is_some()
}

/// JS truthiness over a wire value. Marker objects unwrap to their primitive
/// (`$undefined` → undefined, `$num` → number, `$utf16` → string); every other
/// object/array is truthy.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if js_bridge::js::is_undefined(v) {
                return false;
            }
            if let Some(n) = js_bridge::js::as_number(v) {
                return n != 0.0 && !n.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            if o.len() == 1
                && let Some(b) = o.get("$bigint").and_then(Value::as_str)
            {
                // BigInt: only 0n is falsy.
                return b != "0";
            }
            true
        }
    }
}

/// JS `ToString(v)` for the primitives and plain structures JSON can carry.
/// Objects without a custom `toString` (everything serde_json delivers) give
/// `"[object Object]"`; `Map`/`Set`/typed-array markers give their builtin tag.
/// `$date` would be `Date.prototype.toString` — not reproduced (edge case,
/// see notes); plain JSON has no Dates.
fn to_js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if is_nullish(x) {
                    String::new()
                } else {
                    to_js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if js_bridge::js::is_undefined(v) {
                return "undefined".to_string();
            }
            if let Some(n) = js_bridge::js::as_number(v) {
                return js_bridge::js::number_to_string(n);
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return String::from_utf16_lossy(&u);
            }
            if o.len() == 1 {
                if let Some(b) = o.get("$bigint").and_then(Value::as_str) {
                    return b.to_string();
                }
                if o.contains_key("$map") {
                    return "[object Map]".to_string();
                }
                if o.contains_key("$set") {
                    return "[object Set]".to_string();
                }
                if o.contains_key("$bytes") || o.contains_key("$buffer") {
                    return "[object Uint8Array]".to_string();
                }
            }
            "[object Object]".to_string()
        }
    }
}

/// Property read `v[key]` with JS semantics: only plain objects (not wire
/// markers, which stand for primitives/builtins) carry properties; everything
/// else yields `undefined`.
fn get_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => {
            // Wire markers are single-key objects; a real data object with a
            // marker-shaped sole key is indistinguishable by design.
            if o.len() == 1
                && (o.contains_key("$undefined")
                    || o.contains_key("$num")
                    || o.contains_key("$utf16")
                    || o.contains_key("$date")
                    || o.contains_key("$bigint")
                    || o.contains_key("$map")
                    || o.contains_key("$set")
                    || o.contains_key("$bytes")
                    || o.contains_key("$buffer"))
            {
                return None;
            }
            o.get(key)
        }
        _ => None,
    }
}

/// `SameValueZero` for dedup (`Set.has`/`Set.add` semantics). Numbers compare
/// numerically across plain/`$num` forms (NaN equals NaN); strings compare
/// across plain/`$utf16` forms; distinct plain objects are distinct references.
fn same_value_zero(a: &Value, b: &Value) -> bool {
    if let (Some(x), Some(y)) = (js_bridge::js::as_number(a), js_bridge::js::as_number(b)) {
        return x == y || (x.is_nan() && y.is_nan());
    }
    if let (Some(x), Some(y)) = (as_js_string(a), as_js_string(b)) {
        return x == y;
    }
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        _ => false,
    }
}

/// JS `String.prototype.trim()`: WhiteSpace + LineTerminator, including
/// U+FEFF which Rust's `char::is_whitespace` does not cover. Operates on
/// UTF-16 code units so lone surrogates pass through untouched.
fn js_trim_units(units: &[u16]) -> &[u16] {
    fn is_js_ws(u: u16) -> bool {
        matches!(
            u,
            0x0009..=0x000D
                | 0x0020
                | 0x00A0
                | 0x1680
                | 0x2000..=0x200A
                | 0x2028
                | 0x2029
                | 0x202F
                | 0x205F
                | 0x3000
                | 0xFEFF
        )
    }
    let mut start = 0;
    let mut end = units.len();
    while start < end && is_js_ws(units[start]) {
        start += 1;
    }
    while end > start && is_js_ws(units[end - 1]) {
        end -= 1;
    }
    &units[start..end]
}

/// `/\/sse(\b|\/)/i.test(s)` — case-insensitive search for "/sse" followed by
/// a word boundary or "/". On UTF-16 code units; ASCII needle so byte search on
/// the lossy string is equivalent for well-formed input, but we compare units
/// to stay exact for `$utf16` strings.
fn sse_url_regex(units: &[u16]) -> bool {
    const NEEDLE: &[u16] = &[b'/' as u16, b's' as u16, b's' as u16, b'e' as u16];
    // JS `\w`/`\b` are ASCII-only: non-ASCII units are never word chars.
    let is_word = |u: u16| u < 128 && ((u as u8).is_ascii_alphanumeric() || u == b'_' as u16);
    let lower = |u: u16| {
        if u < 128 {
            (u as u8).to_ascii_lowercase() as u16
        } else {
            u
        }
    };
    for i in 0..units.len().saturating_sub(3) {
        if lower(units[i]) == NEEDLE[0]
            && lower(units[i + 1]) == NEEDLE[1]
            && lower(units[i + 2]) == NEEDLE[2]
            && lower(units[i + 3]) == NEEDLE[3]
        {
            // After "sse": word boundary (next unit non-word or end) or "/".
            match units.get(i + 4) {
                None => return true,
                Some(&n) if n == b'/' as u16 => return true,
                Some(&n) if !is_word(n) => return true,
                _ => {}
            }
        }
    }
    false
}

/// Emit a serde object honoring JS key order: array-index keys first
/// (ascending), then insertion order.
fn js_ordered_object(entries: Vec<(String, Value)>) -> Value {
    let mut idx: Vec<(u64, usize)> = Vec::new();
    let mut order: Vec<(String, Value)> = Vec::with_capacity(entries.len());
    for (k, v) in entries {
        let pos = order.len();
        order.push((k.clone(), v));
        if let Some(n) = (|| {
            if k.is_empty()
                || (k.len() > 1 && k.starts_with('0'))
                || !k.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let n: u64 = k.parse().ok()?;
            (n < 4_294_967_295).then_some(n)
        })() {
            idx.push((n, pos));
        }
    }
    idx.sort_by_key(|(n, _)| *n);
    let mut sorted = Vec::with_capacity(order.len());
    let mut used = vec![false; order.len()];
    for (_, pos) in idx {
        sorted.push(order[pos].clone());
        used[pos] = true;
    }
    for (i, e) in order.into_iter().enumerate() {
        if !used[i] {
            sorted.push(e);
        }
    }
    let mut m = Map::new();
    for (k, v) in sorted {
        m.insert(k, v);
    }
    Value::Object(m)
}

// ─── Ports

/// Port of `getProviderModelsForMapping` (`src/shared/constants/cliTools.js:610`).
///
/// `providers.forEach(conn => …)`: non-array `providers` throws the JS
/// `forEach is not a function` TypeError (null/undefined read `forEach` first).
pub fn get_provider_models_for_mapping(
    providers: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let items = match &providers {
        Value::Array(a) => a,
        Value::Null => {
            return Err("TypeError: Cannot read properties of null (reading 'forEach')".into());
        }
        v if js_bridge::js::is_undefined(v) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'forEach')".into(),
            );
        }
        _ => {
            return Err("TypeError: providers.forEach is not a function".into());
        }
    };
    let mut result = Vec::new();
    for conn in items {
        if is_nullish(conn) {
            let which = if conn.is_null() { "null" } else { "undefined" };
            return Err(format!(
                "TypeError: Cannot read properties of {which} (reading 'isActive')"
            ));
        }
        let is_active = get_prop(conn, "isActive").is_some_and(js_truthy);
        if !is_active {
            continue;
        }
        let test_status = get_prop(conn, "testStatus");
        let ok_status = test_status.is_some_and(|t| {
            matches!(as_js_string(t).as_deref(), Some("active") | Some("success"))
        });
        if !ok_status {
            continue;
        }
        let mut entry = Map::new();
        entry.insert(
            "connectionId".to_string(),
            get_prop(conn, "id")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined),
        );
        entry.insert(
            "provider".to_string(),
            get_prop(conn, "provider")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined),
        );
        entry.insert(
            "name".to_string(),
            get_prop(conn, "name")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined),
        );
        let models = get_prop(conn, "models")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        entry.insert(
            "models".to_string(),
            if js_truthy(&models) {
                models
            } else {
                Value::Array(vec![])
            },
        );
        result.push(Value::Object(entry));
    }
    Ok(Value::Array(result))
}

/// Port of `buildManagedMcpServers` (`src/shared/constants/coworkPlugins.js:36`).
pub fn build_managed_mcp_servers(plugins: serde_json::Value) -> Result<serde_json::Value, String> {
    let list: &[Value] = match &plugins {
        Value::Array(a) => a,
        _ => &[],
    };
    let mut out = Vec::new();
    let mut seen: Vec<Value> = Vec::new();
    for p in list {
        let name = get_prop(p, "name");
        let url = get_prop(p, "url");
        // `!p?.name || !p?.url || seen.has(p.name)` — missing prop reads as
        // undefined (falsy); null/undefined p reads as undefined too.
        let name_val = name.cloned().unwrap_or_else(js_bridge::js::undefined);
        let url_val = url.cloned().unwrap_or_else(js_bridge::js::undefined);
        if !js_truthy(&name_val) || !js_truthy(&url_val) {
            continue;
        }
        if seen.iter().any(|s| same_value_zero(s, &name_val)) {
            continue;
        }
        seen.push(name_val.clone());

        // transport: p.transport || (/\/sse(\b|\/)/i.test(p.url) ? "sse" : "http")
        let transport_prop = get_prop(p, "transport")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        let transport = if js_truthy(&transport_prop) {
            transport_prop
        } else {
            // RegExp.test coerces its argument with ToString first.
            let hay: Vec<u16> = match js_bridge::js::string_units(&url_val) {
                Some(u) => u,
                None => to_js_string(&url_val).encode_utf16().collect(),
            };
            Value::String(if sse_url_regex(&hay) { "sse" } else { "http" }.into())
        };

        let mut entry = Map::new();
        entry.insert("name".to_string(), name_val.clone());
        entry.insert("url".to_string(), url_val.clone());
        entry.insert("transport".to_string(), transport);

        let oauth = get_prop(p, "oauth")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        if js_truthy(&oauth) {
            entry.insert("oauth".to_string(), Value::Bool(true));
        }

        // toolPolicy
        let tool_names = get_prop(p, "toolNames")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        if let Value::Array(tns) = &tool_names
            && !tns.is_empty()
        {
            let prefix = format!("{}-", to_js_string(&name_val));
            let prefix_units: Vec<u16> = prefix.encode_utf16().collect();
            // bare: Set of stripped tool names, insertion-ordered, deduped.
            let mut bare: Vec<String> = Vec::new();
            for raw in tns {
                if !is_js_string(raw) {
                    continue;
                }
                let Some(s) = as_js_string(raw) else { continue };
                if s.is_empty() {
                    continue;
                }
                // while (t.startsWith(prefix)) t = t.slice(prefix.length)
                let mut units: Vec<u16> = s.encode_utf16().collect();
                while units.len() >= prefix_units.len()
                    && units[..prefix_units.len()] == prefix_units[..]
                {
                    units.drain(..prefix_units.len());
                }
                let t = String::from_utf16_lossy(&units);
                if !bare.iter().any(|b| b == &t) {
                    bare.push(t);
                }
            }
            // policy: for each bare t → policy[t]="allow"; policy[`${prefix}${t}`]="allow"
            let mut policy_entries: Vec<(String, Value)> = Vec::new();
            for t in &bare {
                policy_entries.push((t.clone(), Value::String("allow".into())));
                policy_entries.push((format!("{prefix}{t}"), Value::String("allow".into())));
            }
            entry.insert("toolPolicy".to_string(), js_ordered_object(policy_entries));
        }

        out.push(Value::Object(entry));
    }
    Ok(Value::Array(out))
}

/// Port of `keyAccessDeniedMessage` (`src/shared/constants/keyAccess.js:22`).
pub fn key_access_denied_message(
    requested: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(Value::String(format!(
        "This API key is not allowed to use model \"{}\"",
        to_js_string(&requested)
    )))
}

/// Port of `getModelKind` (`src/shared/constants/models.js:40`).
///
/// `m?.kind || m?.type || fallback` — both reads are optional-chained, so a
/// nullish `m` yields `fallback` (default `null`).
pub fn get_model_kind(
    m: serde_json::Value,
    fallback: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let fallback = fallback.unwrap_or(Value::Null);
    if is_nullish(&m) {
        return Ok(fallback);
    }
    if let Some(kind) = get_prop(&m, "kind")
        && js_truthy(kind)
    {
        return Ok(kind.clone());
    }
    if let Some(ty) = get_prop(&m, "type")
        && js_truthy(ty)
    {
        return Ok(ty.clone());
    }
    Ok(fallback)
}

/// Port of `isSttTransport` (`src/shared/constants/models.js:64`).
/// `STT_TRANSPORT_META` has exactly one key: `"gemini-live"`.
pub fn is_stt_transport(transport: serde_json::Value) -> Result<serde_json::Value, String> {
    let Some(units) = js_bridge::js::string_units(&transport) else {
        return Ok(Value::Bool(false));
    };
    let trimmed = js_trim_units(&units);
    const NEEDLE: &[u16] = &[
        b'g' as u16,
        b'e' as u16,
        b'm' as u16,
        b'i' as u16,
        b'n' as u16,
        b'i' as u16,
        b'-' as u16,
        b'l' as u16,
        b'i' as u16,
        b'v' as u16,
        b'e' as u16,
    ];
    Ok(Value::Bool(trimmed == NEEDLE))
}

/// Port of `isOpenAICompatibleProvider` (`src/shared/constants/providers.js:91`).
pub fn is_open_ai_compatible_provider(
    provider_id: serde_json::Value,
) -> Result<serde_json::Value, String> {
    const PREFIX: &str = "openai-compatible-";
    let units = js_bridge::js::string_units(&provider_id);
    let hit = units.is_some_and(|u| {
        let p: Vec<u16> = PREFIX.encode_utf16().collect();
        u.len() >= p.len() && u[..p.len()] == p[..]
    });
    Ok(Value::Bool(hit))
}

/// Port of `isAnthropicCompatibleProvider` (`src/shared/constants/providers.js:95`).
pub fn is_anthropic_compatible_provider(
    provider_id: serde_json::Value,
) -> Result<serde_json::Value, String> {
    const PREFIX: &str = "anthropic-compatible-";
    let units = js_bridge::js::string_units(&provider_id);
    let hit = units.is_some_and(|u| {
        let p: Vec<u16> = PREFIX.encode_utf16().collect();
        u.len() >= p.len() && u[..p.len()] == p[..]
    });
    Ok(Value::Bool(hit))
}

/// Port of `isCustomEmbeddingProvider` (`src/shared/constants/providers.js:99`).
pub fn is_custom_embedding_provider(
    provider_id: serde_json::Value,
) -> Result<serde_json::Value, String> {
    const PREFIX: &str = "custom-embedding-";
    let units = js_bridge::js::string_units(&provider_id);
    let hit = units.is_some_and(|u| {
        let p: Vec<u16> = PREFIX.encode_utf16().collect();
        u.len() >= p.len() && u[..p.len()] == p[..]
    });
    Ok(Value::Bool(hit))
}

/// Port of `getSkillRawUrl` (`src/shared/constants/skills.js:72`).
pub fn get_skill_raw_url(id: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(Value::String(format!(
        "https://raw.githubusercontent.com/decolua/9router/refs/heads/master/skills/{}/SKILL.md",
        to_js_string(&id)
    )))
}

/// Port of `getSkillBlobUrl` (`src/shared/constants/skills.js:76`).
pub fn get_skill_blob_url(id: serde_json::Value) -> Result<serde_json::Value, String> {
    Ok(Value::String(format!(
        "https://github.com/decolua/9router/blob/master/skills/{}/SKILL.md",
        to_js_string(&id)
    )))
}

/// Port of `isValidModel` (`src/shared/constants/models.js:27`).
pub fn is_valid_model(
    alias_or_id: serde_json::Value,
    model_id: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&alias_or_id, &model_id);
    Err("js_only: isValidModel (src/shared/constants/models.js) stays JS — needs provider/model data tables".to_string())
}
/// Port of `getProviderByAlias` (`src/shared/constants/providers.js:114`).
pub fn get_provider_by_alias(alias: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &alias;
    Err("js_only: getProviderByAlias (src/shared/constants/providers.js) stays JS — needs provider/model data tables".to_string())
}
/// Port of `resolveProviderId` (`src/shared/constants/providers.js:124`).
pub fn resolve_provider_id(alias_or_id: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &alias_or_id;
    Err("js_only: resolveProviderId (src/shared/constants/providers.js) stays JS — needs provider/model data tables".to_string())
}
/// Port of `getProviderAlias` (`src/shared/constants/providers.js:130`).
pub fn get_provider_alias(provider_id: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &provider_id;
    Err("js_only: getProviderAlias (src/shared/constants/providers.js) stays JS — needs provider/model data tables".to_string())
}
/// Port of `getProvidersByKind` (`src/shared/constants/providers.js:149`).
pub fn get_providers_by_kind(kind: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &kind;
    Err("js_only: getProvidersByKind (src/shared/constants/providers.js) stays JS — needs provider/model data tables".to_string())
}
