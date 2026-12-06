//! Port of `open-sse/providers/thinkingLevels.js` — per-model thinking-level
//! resolution for the UI level picker. `getCapabilitiesForModel` and
//! `matchPattern` are NOT re-implemented here: the JS adapter resolves caps
//! via `rust/provider-capabilities` and the port receives them as an argument
//! (`getThinkingLevels(provider, model, caps)`). The `kiro` early return
//! (`resolveKiroEffortPath`) stays in JS — it lives in config/kiroConstants.js.
//!
//! Data lives in `thinking-levels-data.json` (module-private `L`,
//! `FORMAT_LEVELS`, `CODEX_GPT_5_6_LEVELS`, `CLAUDE_NO_XHIGH`,
//! `PATTERN_THINKING` plus the `cx` slice of `PROVIDER_MODELS`).

use regex::Regex;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

static DATA: LazyLock<Value> = LazyLock::new(|| {
    js_bridge::js::from_json(include_str!("../thinking-levels-data.json"))
        .expect("thinking-levels-data.json")
});

fn format_levels() -> &'static Map<String, Value> {
    DATA["FORMAT_LEVELS"].as_object().unwrap()
}
fn pattern_thinking() -> &'static [Value] {
    DATA["PATTERN_THINKING"].as_array().unwrap()
}
fn cx_models() -> &'static [Value] {
    DATA["CX_MODELS"].as_array().unwrap()
}
fn codex_gpt_5_6_levels() -> &'static Value {
    &DATA["CODEX_GPT_5_6_LEVELS"]
}
fn l_base() -> &'static Value {
    &DATA["L"]["base"]
}

/// Precompiled globs for the fixed PATTERN_THINKING table (pattern strings are
/// plain; `caps`/`levels` ride along for the hit).
static PATTERN_RES: LazyLock<Vec<(Option<String>, Regex, Value)>> = LazyLock::new(|| {
    pattern_thinking()
        .iter()
        .map(|e| {
            let provider = prop(e, "provider")
                .and_then(|p| p.as_str())
                .map(|s| s.to_string());
            let pat = prop(e, "pattern").and_then(|p| p.as_str()).unwrap_or("");
            let levels = prop(e, "levels").cloned().unwrap_or(Value::Null);
            (provider, compile_glob(pat), levels)
        })
        .collect()
});

static OPENAI_MAX_EFFORT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^|/)gpt-(?:5\.6|6)(?:[.-]|$)").unwrap());

// ---- JS value helpers (shared semantics with provider-capabilities) ----------

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if let Some(x) = o.get("$num") {
                return !matches!(x.as_str(), Some("NaN") | Some("-0"));
            }
            if let Some(x) = o.get("$bigint") {
                return x
                    .as_str()
                    .map(|s| !s.trim_start_matches('-').trim_start_matches('0').is_empty())
                    .unwrap_or(true);
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            true
        }
    }
}

/// Named property read on a plain data object; `$undefined` counts as absent.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !js_bridge::js::is_undefined(x)),
        _ => None,
    }
}

fn units_of(v: &Value) -> Option<Vec<u16>> {
    js_bridge::js::string_units(v)
}

fn units_to_string(u: &[u16]) -> String {
    String::from_utf16_lossy(u)
}

/// OrdinaryToPrimitive with string hint.
fn to_primitive_string(v: &Value) -> Result<String, String> {
    if let Some(o) = v.as_object() {
        for key in ["toString", "valueOf"] {
            match o.get(key) {
                Some(_) => continue,
                None if key == "toString" => return Ok("[object Object]".into()),
                None => {}
            }
        }
    }
    Err("TypeError: Cannot convert object to primitive value".into())
}

/// `String(v)` / ToString with full object semantics.
fn js_to_string(v: &Value) -> Result<String, String> {
    if is_undef(v) {
        return Ok("undefined".into());
    }
    match v {
        Value::Null => Ok("null".into()),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Number(n) => Ok(js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))),
        Value::String(s) => Ok(s.clone()),
        Value::Array(a) => {
            let mut parts = Vec::with_capacity(a.len());
            for x in a {
                if x.is_null() || is_undef(x) {
                    parts.push(String::new());
                } else {
                    parts.push(js_to_string(x)?);
                }
            }
            Ok(parts.join(","))
        }
        Value::Object(o) => {
            if let Some(u) = units_of(v) {
                return Ok(units_to_string(&u));
            }
            if let Some(x) = o.get("$num") {
                return Ok(match x.as_str() {
                    Some("NaN") => "NaN".into(),
                    Some("Infinity") => "Infinity".into(),
                    Some("-Infinity") => "-Infinity".into(),
                    _ => "0".into(),
                });
            }
            if let Some(x) = o.get("$bigint") {
                return Ok(x.as_str().unwrap_or("").to_string());
            }
            if let Some(d) = o.get("$date") {
                let s = d.as_str().unwrap_or("");
                return Ok(if s == "Invalid" {
                    "Invalid Date".into()
                } else {
                    s.to_string()
                });
            }
            if let Some(bytes) = o.get("$buffer").and_then(|b| b.as_array()) {
                let bs: Vec<u8> = bytes
                    .iter()
                    .filter_map(|b| {
                        let n = js_to_number(b).ok()?;
                        Some(if n.is_finite() {
                            n.trunc().rem_euclid(256.0) as u8
                        } else {
                            0
                        })
                    })
                    .collect();
                return Ok(String::from_utf8_lossy(&bs).into_owned());
            }
            if let Some(bytes) = o.get("$bytes").and_then(|b| b.as_array()) {
                return Ok(bytes
                    .iter()
                    .map(|b| match js_to_number(b) {
                        Ok(n) if n.is_finite() => (n.trunc().rem_euclid(256.0) as i64).to_string(),
                        _ => "NaN".into(),
                    })
                    .collect::<Vec<_>>()
                    .join(","));
            }
            if o.contains_key("$map") {
                return Ok("[object Map]".into());
            }
            if o.contains_key("$set") {
                return Ok("[object Set]".into());
            }
            if let Some(r) = o.get("$regexp") {
                let src = r.get("source").and_then(|s| s.as_str()).unwrap_or("");
                let fl = r.get("flags").and_then(|s| s.as_str()).unwrap_or("");
                return Ok(format!("/{src}/{fl}"));
            }
            to_primitive_string(v)
        }
    }
}

/// ToNumber with JS semantics.
fn js_to_number(v: &Value) -> Result<f64, String> {
    if is_undef(v) {
        return Ok(f64::NAN);
    }
    match v {
        Value::Null => Ok(0.0),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::Number(n) => Ok(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => Ok(js_string_to_number(s)),
        Value::Array(a) => {
            if a.is_empty() {
                return Ok(0.0);
            }
            let mut parts = Vec::with_capacity(a.len());
            for x in a {
                if x.is_null() || is_undef(x) {
                    parts.push(String::new());
                } else {
                    parts.push(js_to_string(x)?);
                }
            }
            Ok(js_string_to_number(&parts.join(",")))
        }
        Value::Object(o) => {
            if let Some(u) = units_of(v) {
                return Ok(js_string_to_number(&units_to_string(&u)));
            }
            if let Some(x) = o.get("$num") {
                return Ok(match x.as_str() {
                    Some("NaN") => f64::NAN,
                    Some("Infinity") => f64::INFINITY,
                    Some("-Infinity") => f64::NEG_INFINITY,
                    Some("-0") => -0.0,
                    _ => f64::NAN,
                });
            }
            if o.contains_key("$bigint") {
                return Err("TypeError: Cannot convert a BigInt value to a number".into());
            }
            if o.contains_key("$date") {
                let s = o.get("$date").and_then(|d| d.as_str()).unwrap_or("");
                return Ok(iso_to_ms(s));
            }
            let s = js_to_string(v)?;
            Ok(js_string_to_number(&s))
        }
    }
}

/// `$date` marker payload → epoch ms.
fn iso_to_ms(s: &str) -> f64 {
    if s == "Invalid" || s.len() < 20 {
        return f64::NAN;
    }
    let b = s.as_bytes();
    let num = |i: usize, n: usize| -> Option<i64> {
        let t = std::str::from_utf8(&b[i..i + n]).ok()?;
        t.parse::<i64>().ok()
    };
    let (Some(y), Some(mo), Some(d)) = (num(0, 4), num(5, 2), num(8, 2)) else {
        return f64::NAN;
    };
    let (Some(h), Some(mi), Some(sec)) = (num(11, 2), num(14, 2), num(17, 2)) else {
        return f64::NAN;
    };
    let mut ms_frac = 0i64;
    if b.get(19) == Some(&b'.') {
        let mut digits = String::new();
        for &byte in b.iter().take(s.len().min(23)).skip(20) {
            if byte.is_ascii_digit() {
                digits.push(byte as char);
            } else {
                break;
            }
        }
        while digits.len() < 3 {
            digits.push('0');
        }
        ms_frac = digits.parse::<i64>().unwrap_or(0);
    }
    let y_adj = if mo <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let secs = days * 86400 + h * 3600 + mi * 60 + sec;
    (secs as f64) * 1000.0 + ms_frac as f64
}

/// ECMAScript StringNumericLiteral → Number.
fn js_string_to_number(s: &str) -> f64 {
    let is_js_ws = |c: char| {
        matches!(
            c,
            '\u{0009}'..='\u{000d}'
                | ' '
                | '\u{00a0}'
                | '\u{1680}'
                | '\u{2000}'..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
        )
    };
    let t = s.trim_matches(is_js_ws);
    if t.is_empty() {
        return 0.0;
    }
    let lower = t.to_ascii_lowercase();
    if lower == "infinity" || lower == "+infinity" {
        return f64::INFINITY;
    }
    if lower == "-infinity" {
        return f64::NEG_INFINITY;
    }
    for (prefix, radix) in [("0x", 16), ("0b", 2), ("0o", 8)] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            return u128::from_str_radix(rest, radix)
                .map(|n| n as f64)
                .unwrap_or(f64::NAN);
        }
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// ToPropertyKey: ToPrimitive(string hint) then ToString.
fn to_property_key(v: &Value) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Object(o) => {
            if is_undef(v) {
                return Ok("undefined".into());
            }
            if let Some(u) = units_of(v) {
                return Ok(units_to_string(&u));
            }
            if let Some(x) = o.get("$num") {
                return Ok(match x.as_str() {
                    Some("NaN") => "NaN".into(),
                    Some("Infinity") => "Infinity".into(),
                    Some("-Infinity") => "-Infinity".into(),
                    _ => "0".into(),
                });
            }
            if let Some(x) = o.get("$bigint") {
                return Ok(x.as_str().unwrap_or("").to_string());
            }
            if let Some(d) = o.get("$date") {
                let s = d.as_str().unwrap_or("");
                return Ok(if s == "Invalid" {
                    "Invalid Date".into()
                } else {
                    s.to_string()
                });
            }
            if let Some(bytes) = o.get("$buffer").and_then(|b| b.as_array()) {
                let bs: Vec<u8> = bytes
                    .iter()
                    .filter_map(|b| b.as_u64().map(|n| (n & 0xff) as u8))
                    .collect();
                return Ok(String::from_utf8_lossy(&bs).into_owned());
            }
            if let Some(bytes) = o.get("$bytes").and_then(|b| b.as_array()) {
                return Ok(bytes
                    .iter()
                    .map(|b| {
                        b.as_u64()
                            .map(|n| ((n & 0xff) as i64).to_string())
                            .unwrap_or_else(|| "NaN".into())
                    })
                    .collect::<Vec<_>>()
                    .join(","));
            }
            if o.contains_key("$map") {
                return Ok("[object Map]".into());
            }
            if o.contains_key("$set") {
                return Ok("[object Set]".into());
            }
            if let Some(r) = o.get("$regexp") {
                let src = r.get("source").and_then(|s| s.as_str()).unwrap_or("");
                let fl = r.get("flags").and_then(|s| s.as_str()).unwrap_or("");
                return Ok(format!("/{src}/{fl}"));
            }
            to_primitive_string(v)
        }
        other => js_to_string(other),
    }
}

// ---- prototype-chain slot model ----------------------------------------------

#[derive(Clone, Debug)]
enum Slot {
    Val(Value),
    Fn {
        alias: Option<&'static str>,
        func_name: &'static str,
    },
    ObjProto,
    Undef,
}

impl Slot {
    fn truthy(&self) -> bool {
        match self {
            Slot::Val(v) => js_truthy(v),
            Slot::Undef => false,
            _ => true,
        }
    }

    fn to_value(&self) -> Value {
        match self {
            Slot::Val(v) => v.clone(),
            Slot::Fn {
                alias, func_name, ..
            } => {
                if let Some(a) = alias {
                    json!({ "$aliasproto": a })
                } else {
                    json!({ "$function": func_name })
                }
            }
            Slot::ObjProto => json!({}),
            Slot::Undef => js_bridge::js::undefined(),
        }
    }
}

const OBJ_PROTO_FNS: &[&str] = &[
    "toString",
    "toLocaleString",
    "valueOf",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];

fn obj_proto_member(key: &str) -> Option<Slot> {
    match key {
        "__proto__" => Some(Slot::ObjProto),
        "constructor" => Some(Slot::Fn {
            alias: Some("constructor"),
            func_name: "Object",
        }),
        _ => OBJ_PROTO_FNS.iter().find(|n| **n == key).map(|n| Slot::Fn {
            alias: Some(n),
            func_name: n,
        }),
    }
}

/// `TABLE[key]` — own prop then Object.prototype members.
fn table_lookup(table: &'static Map<String, Value>, key: &str) -> Slot {
    if let Some(v) = table.get(key) {
        return Slot::Val(v.clone());
    }
    obj_proto_member(key).unwrap_or(Slot::Undef)
}

// ---- glob matching ------------------------------------------------------------

/// `"^" + glob.split("*").map(escape).join(".*") + "$"` with /i — JS `.`
/// excludes \n \r \u2028 \u2029.
fn compile_glob(pat: &str) -> Regex {
    let joiner = r"[^\n\r\u{2028}\u{2029}]*";
    let body = pat
        .split('*')
        .map(regex::escape)
        .collect::<Vec<_>>()
        .join(joiner);
    Regex::new(&format!("(?i)^(?:{body})$")).expect("matchPattern regex")
}

// ---- thinking-levels logic -----------------------------------------------------

/// `String(model || "")`.
fn model_string(v: &Value) -> Result<String, String> {
    let picked = if js_truthy(v) { v.clone() } else { json!("") };
    js_to_string(&picked)
}

/// ECMAScript `\s`.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000d}'
            | ' '
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// `s.replace(/\([^()]+\)\s*$/, "")` — strip a trailing parenthesized group
/// plus trailing JS whitespace. The regex needs ≥1 non-paren char inside and
/// the match must reach end-of-string.
fn strip_trailing_paren(s: &str) -> String {
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let mut end = chars.len();
    while end > 0 && is_js_space(chars[end - 1].1) {
        end -= 1;
    }
    if end == 0 || chars[end - 1].1 != ')' {
        return s.to_string();
    }
    let close = end - 1;
    let mut i = close;
    let mut open = None;
    while i > 0 {
        i -= 1;
        match chars[i].1 {
            '(' => {
                open = Some(i);
                break;
            }
            ')' => break,
            _ => {}
        }
    }
    match open {
        // ≥1 non-paren char between the parens.
        Some(j) if close > j + 1 => s[..chars[j].0].to_string(),
        _ => s.to_string(),
    }
}

/// `v === "literal"` where v may be a plain or `$utf16` string.
fn strict_eq_str(v: &Value, lit: &str) -> bool {
    match v {
        Value::String(s) => s == lit,
        _ => units_of(v).is_some_and(|u| units_to_string(&u) == lit),
    }
}

/// `caps.thinkingCanDisable === false` — strict, primitives only.
fn is_strict_false(v: &Value) -> bool {
    matches!(v, Value::Bool(false))
}

/// `levels.filter((l) => l !== "none")` with JS member-call errors.
fn filter_none(levels: Value) -> Result<Value, String> {
    match levels {
        Value::Array(a) => Ok(Value::Array(
            a.into_iter()
                .filter(|l| !(matches!(l, Value::String(s) if s == "none")))
                .collect(),
        )),
        Value::Null => Err("TypeError: Cannot read properties of null (reading 'filter')".into()),
        v if is_undef(&v) => {
            Err("TypeError: Cannot read properties of undefined (reading 'filter')".into())
        }
        _ => Err("TypeError: levels.filter is not a function".into()),
    }
}

/// `getThinkingLevels(provider, model)` — `caps` is injected by the JS
/// adapter (resolved via provider-capabilities' getCapabilitiesForModel).
/// The kiro early-return stays in the adapter (resolveKiroEffortPath is JS).
pub fn get_thinking_levels(provider: Value, model: Value, caps: Value) -> Result<Value, String> {
    let reasoning = prop(&caps, "reasoning")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    if !js_truthy(&reasoning) {
        return Ok(Value::Null);
    }
    let base_id = strip_trailing_paren(&model_string(&model)?);

    // modelLevels — codex registry slice only.
    let mut model_levels: Option<Value> = None;
    if strict_eq_str(&provider, "codex") {
        for e in cx_models() {
            if prop(e, "id").and_then(|i| i.as_str()) == Some(base_id.as_str()) {
                model_levels = prop(e, "thinkingLevels").cloned();
                break;
            }
        }
    }

    // PATTERN_THINKING.find — provider gate then matchPattern(pattern, model).
    let mut hit_levels: Option<Value> = None;
    for (ep, re, levels) in PATTERN_RES.iter() {
        let provider_ok = match ep {
            None => true,
            Some(p) => strict_eq_str(&provider, p),
        };
        if !provider_ok {
            continue;
        }
        // matchPattern(pattern, model) → test(ToString(model)).
        let ms = js_to_string(&model)?;
        if re.is_match(&ms) {
            hit_levels = Some(levels.clone());
            break;
        }
    }

    let openai_max = model_string(&provider)?.starts_with("openai-compatible-")
        && OPENAI_MAX_EFFORT.is_match(&base_id);

    // levels = modelLevels || hit?.levels || (openaiMax ? CODEX : null)
    //          || FORMAT_LEVELS[caps.thinkingFormat] || L.base
    // `||` short-circuits — FORMAT_LEVELS is only touched when earlier
    // operands are falsy (its key coercion can throw).
    let mut levels: Option<Value> = None;
    for cand in [model_levels, hit_levels] {
        if let Some(v) = cand
            && js_truthy(&v)
        {
            levels = Some(v);
            break;
        }
    }
    if levels.is_none() && openai_max {
        levels = Some(codex_gpt_5_6_levels().clone());
    }
    if levels.is_none() {
        let tf = prop(&caps, "thinkingFormat")
            .cloned()
            .unwrap_or_else(js_bridge::js::undefined);
        let key = to_property_key(&tf)?;
        let hit = table_lookup(format_levels(), &key);
        if hit.truthy() {
            levels = Some(hit.to_value());
        }
    }
    let levels = levels.unwrap_or_else(|| l_base().clone());

    let tcd = prop(&caps, "thinkingCanDisable")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    if is_strict_false(&tcd) {
        return filter_none(levels);
    }
    Ok(levels)
}

// ---- kiro effort path ---------------------------------------------------------
//
// Mirrors `resolveKiroEffortPath` / `parseClaudeVersion` in
// `open-sse/config/kiroConstants.js` — inlined here because the kiro early
// return inside getThinkingLevels must run BEFORE getCapabilitiesForModel,
// which the JS adapter performs. Porting the predicate keeps the ordering
// exact without requiring the ESM config graph from index.cjs.

static KIRO_GPT56: LazyLock<Regex> = LazyLock::new(|| {
    // /(?:^|[/.])gpt[/.]5[/.]6(?:[/.]|$)/ on the normalized (lowercased,
    // '-'→'.') model. No `.` wildcard — all atoms are literals/classes.
    Regex::new(r"(?:^|[/.])gpt[/.]5[/.]6(?:[/.]|$)").unwrap()
});

static KIRO_CLAUDE_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    // /(?:^|[/.])claude(?:[/.][a-z]+)*[/.](\d+)(?:[/.](\d+))?(?:[/.]|$)/
    // `\d` → `[0-9]`: JS \d is ASCII-only; Rust \d is Unicode-aware.
    Regex::new(r"(?:^|[/.])claude(?:[/.][a-z]+)*[/.]([0-9]+)(?:[/.]([0-9]+))?(?:[/.]|$)").unwrap()
});

/// `model.toLowerCase().replace(/-/g, ".")`.
fn kiro_normalize(units: &[u16]) -> String {
    units_to_string(units).to_lowercase().replace('-', ".")
}

/// `parseClaudeVersion(model)` — returns (major, minor) as f64; minor is
/// `None` for the JS `null` case. `Number(digits)` overflow → Infinity,
/// matching JS.
fn parse_claude_version(normalized: &str) -> Option<(f64, Option<f64>)> {
    let caps = KIRO_CLAUDE_VERSION.captures(normalized)?;
    let major = caps[1].parse::<f64>().unwrap_or(f64::INFINITY);
    let minor = caps
        .get(2)
        .map(|m| m.as_str().parse::<f64>().unwrap_or(f64::INFINITY));
    Some((major, minor))
}

/// `resolveKiroEffortPath(model)` — "reasoning" | "output_config" | null.
/// `units_of` is the `typeof model === "string"` check (plain strings and
/// $utf16 markers both count; everything else yields JS null).
pub fn kiro_effort_path(model: &Value) -> Value {
    let Some(units) = units_of(model) else {
        return Value::Null;
    };
    let normalized = kiro_normalize(&units);
    if KIRO_GPT56.is_match(&normalized) {
        return Value::String("reasoning".into());
    }
    if !normalized.contains("claude") {
        return Value::Null;
    }
    let Some((major, minor)) = parse_claude_version(&normalized) else {
        return Value::Null;
    };
    let date_suffix_minor = minor.is_some_and(|m| m >= 1000.0);
    let gated = major < 4.0
        || (major == 4.0
            && (minor.is_none() || minor.is_some_and(|m| m <= 5.0) || date_suffix_minor));
    if gated {
        Value::Null
    } else {
        Value::String("output_config".into())
    }
}
