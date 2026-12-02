//! Typed API for `open-sse/executors/deepseek-web/stream-format.js` — the
//! pure DeepSeek stream content/citation formatting slice (5 exports).
//!
//! Domain: `&str` model/text inputs (JS `String.prototype` receivers —
//! non-strings throw `TypeError`s the typed API cannot express) and
//! `&[serde_json::Value]` citation lists for `append_search_citations`.
//! `$undefined`/`$num` wire markers are honored as JS `undefined`/the
//! encoded number; `$buffer`/`$bytes` are honored inside citation field
//! coercion. Lone-surrogate strings (`$utf16`) and exotic receivers
//! (objects with `.length`/`.filter`, `instanceof` checks) are
//! unrepresentable — callers pass plain JSON.
//!
//! JS semantics preserved: `toLowerCase`+`includes` model checks,
//! `replace(/FINISHED/g)` then ordered-alternation prefix strip,
//! `/\[citation:(\d+)\]/g` rewrite (drop for `search-silent`, else
//! `[N]`), citation filter on truthy `cite_index`, V8-faithful stable
//! sort by `(cite_index || 0)` numeric coercion, and template-literal
//! `[${ci}]: [${title}](${url})` ToString coercion.

use js_bridge::js::{as_number, is_undefined, number_to_string};
use serde_json::Value;

/// `model.toLowerCase()` — JS `String.prototype.toLowerCase` (Unicode
/// default case mapping) then substring checks.
fn lowered(s: &str) -> String {
    s.to_lowercase()
}

/// `isThinkingModel(model)` — `m.includes("think" || "r1" || "reason")`.
pub fn is_thinking_model(model: &str) -> bool {
    let m = lowered(model);
    m.contains("think") || m.contains("r1") || m.contains("reason")
}

/// `isSearchModel(model)` — `m.includes("search" || "fold")`.
pub fn is_search_model(model: &str) -> bool {
    let m = lowered(model);
    m.contains("search") || m.contains("fold")
}

/// JS `\s` whitespace set (White_Space + FEFF minus NEL etc.).
fn is_js_ws(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r'
            | ' '
            | '\u{a0}'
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

/// `text.replace(/FINISHED/g, "")` — case-sensitive literal, all
/// occurrences. Byte scan is UTF-8 safe: `FINISHED` is pure ASCII and
/// cannot match inside a multi-byte sequence.
fn strip_finished(text: &str) -> String {
    const F: &[u8] = b"FINISHED";
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(F) {
            i += F.len();
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    // Removing ASCII-only bytes preserves UTF-8 validity.
    String::from_utf8(out).expect("ASCII-only removal preserves UTF-8")
}

/// `/^(SEARCH|WEB_SEARCH|SEARCHING)\s*/i` — ordered alternation, first
/// match wins (`SEARCH` before `WEB_SEARCH` before `SEARCHING`, so
/// `"searching x"` strips only `"search"` leaving `"ing x"`), then JS
/// `\s*`.
fn strip_prefix(text: &str) -> &str {
    const ALTS: [&str; 3] = ["search", "web_search", "searching"];
    let b = text.as_bytes();
    for alt in ALTS {
        let ab = alt.as_bytes();
        if b.len() >= ab.len() && b[..ab.len()].eq_ignore_ascii_case(ab) {
            // The matched prefix is pure ASCII → `alt.len()` is a char
            // boundary.
            return text[alt.len()..].trim_start_matches(is_js_ws);
        }
    }
    text
}

/// `cleanDeepSeekToken(text)`.
pub fn clean_deep_seek_token(text: &str) -> String {
    strip_prefix(&strip_finished(text)).to_string()
}

/// `/\[citation:(\d+)\]/g` — `silent` drops the whole match, else emits
/// `[digits]`. ASCII literals only; byte scan preserves UTF-8.
fn map_citations(text: &str, silent: bool) -> String {
    const PREFIX: &[u8] = b"[citation:";
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'[' && b[i..].starts_with(PREFIX) {
            let mut j = i + PREFIX.len();
            let d0 = j;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            if j > d0 && j < b.len() && b[j] == b']' {
                if !silent {
                    out.push('[');
                    out.push_str(&text[d0..j]);
                    out.push(']');
                }
                i = j + 1;
                continue;
            }
        }
        // Copy one full UTF-8 char.
        let ch_len = text[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&text[i..i + ch_len]);
        i += ch_len;
    }
    out
}

/// `formatStreamContent(raw, model)` — clean first (its `replace`
/// errors precede any model access in JS), then citation remap when
/// the model is a search model; `search-silent` drops citations.
pub fn format_stream_content(raw: &str, model: &str) -> String {
    let text = clean_deep_seek_token(raw);
    let m = lowered(model);
    if !(m.contains("search") || m.contains("fold")) {
        return text;
    }
    map_citations(&text, m.contains("search-silent"))
}

/// Member lookup on a plain JSON object; anything else yields JS
/// `undefined` (`None`).
fn member<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?.get(key)
}

/// JS truthiness for plain JSON + `$undefined`/`$num`/`$bigint`
/// markers. Arrays and non-null objects are always truthy.
fn js_truthy(v: &Value) -> bool {
    if is_undefined(v) {
        return false;
    }
    if let Some(n) = as_number(v) {
        return n != 0.0 && !n.is_nan();
    }
    if let Some(b) = marker(v, "$bigint").and_then(Value::as_str) {
        return b != "0";
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// JS `Number(string)` on the trimmed string: `""`→0, `Infinity`
/// spellings, `0x`/`0o`/`0b` integer literals, else decimal parse.
fn js_str_to_number(s: &str) -> f64 {
    let t = s.trim_matches(is_js_ws);
    if t.is_empty() {
        return 0.0;
    }
    if t == "Infinity" || t == "+Infinity" {
        return f64::INFINITY;
    }
    if t == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    let (neg, body) = if let Some(r) = t.strip_prefix('-') {
        (true, r)
    } else {
        (false, t.strip_prefix('+').unwrap_or(t))
    };
    // A second sign is not part of a JS numeric literal.
    if body.starts_with(['+', '-']) {
        return f64::NAN;
    }
    let bb = body.as_bytes();
    let radix = if bb.len() > 2 && bb[..2].eq_ignore_ascii_case(b"0x") {
        Some(16)
    } else if bb.len() > 2 && bb[..2].eq_ignore_ascii_case(b"0o") {
        Some(8)
    } else if bb.len() > 2 && bb[..2].eq_ignore_ascii_case(b"0b") {
        Some(2)
    } else {
        None
    };
    if let Some(base) = radix {
        let digits = &body[2..];
        let valid = !digits.is_empty()
            && digits.chars().all(|c| c.is_digit(base));
        if !valid {
            return f64::NAN;
        }
        // Fold into f64 — matches JS's exact-then-round for huge literals.
        let mut acc = 0.0f64;
        for c in digits.chars() {
            acc = acc * base as f64 + c.to_digit(base).unwrap() as f64;
        }
        return if neg { -acc } else { acc };
    }
    // Decimal: restrict to JS numeric characters so Rust's `inf`/
    // `NaN` spellings cannot leak through.
    let ok = !body.is_empty()
        && body
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
        && body.chars().any(|c| c.is_ascii_digit());
    if !ok {
        return f64::NAN;
    }
    match body.parse::<f64>() {
        Ok(n) => {
            if neg {
                -n
            } else {
                n
            }
        }
        Err(_) => f64::NAN,
    }
}

/// JS `ToNumber` for plain JSON + markers. `$bigint` throws the same
/// TypeError V8 raises inside the sort comparator.
fn js_to_number(v: &Value) -> Result<f64, String> {
    if is_undefined(v) {
        return Ok(f64::NAN);
    }
    if let Some(n) = as_number(v) {
        return Ok(n);
    }
    if is_bigint_marker(v) {
        return Err("Cannot convert a BigInt value to a number".into());
    }
    match v {
        Value::Null => Ok(0.0),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => Ok(js_str_to_number(s)),
        Value::Array(items) => {
            // Number([...]) → ToPrimitive → join(',') → Number.
            let mut parts = Vec::with_capacity(items.len());
            for x in items {
                parts.push(if x.is_null() || is_undefined(x) {
                    String::new()
                } else {
                    template_string(x)?
                });
            }
            Ok(js_str_to_number(&parts.join(",")))
        }
        _ => Ok(f64::NAN),
    }
}

fn is_bigint_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$bigint"))
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// Template-literal `${x}` ToString coercion (JS `` `${x}` ``), for
/// citation fields: strings verbatim, V8-exact number printing, bools,
/// `null`/`undefined`, array `join(",")` (nullish → `""`), plain objects
/// → `[object Object]`, `$buffer` → UTF-8 decode, `$bytes` → `","`-join
/// of coerced byte values.
fn template_string(v: &Value) -> Result<String, String> {
    if let Some(s) = v.as_str() {
        return Ok(s.to_string());
    }
    if let Some(n) = as_number(v) {
        return Ok(number_to_string(n));
    }
    if is_undefined(v) {
        return Ok("undefined".into());
    }
    if is_bigint_marker(v) {
        return Ok(marker(v, "$bigint")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string());
    }
    match v {
        Value::Null => Ok("null".into()),
        Value::Bool(b) => Ok(if *b { "true" } else { "false" }.into()),
        Value::Array(items) => {
            let mut parts = Vec::with_capacity(items.len());
            for x in items {
                parts.push(if x.is_null() || is_undefined(x) {
                    String::new()
                } else {
                    template_string(x)?
                });
            }
            Ok(parts.join(","))
        }
        Value::Object(_) => {
            if let Some(buf) = marker(v, "$buffer").and_then(Value::as_array) {
                let data: Vec<u8> = buf
                    .iter()
                    .map(|x| {
                        let n = js_to_number(x).unwrap_or(f64::NAN);
                        if n.is_finite() {
                            n.trunc().rem_euclid(256.0) as u8
                        } else {
                            0
                        }
                    })
                    .collect();
                return Ok(String::from_utf8_lossy(&data).into_owned());
            }
            if let Some(bytes) = marker(v, "$bytes").and_then(Value::as_array) {
                let joined = bytes
                    .iter()
                    .map(|x| {
                        let n = js_to_number(x).unwrap_or(f64::NAN);
                        let b = if n.is_finite() {
                            n.trunc().rem_euclid(256.0) as u8
                        } else {
                            0
                        };
                        b.to_string()
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                return Ok(joined);
            }
            Ok("[object Object]".into())
        }
        _ => Ok(String::new()),
    }
}

/// Sort key `(r.cite_index || 0)` coerced via `Number()`; falsy → 0.
fn cite_index_num(r: &Value) -> Result<f64, String> {
    let ci = member(r, "cite_index");
    match ci {
        Some(c) if js_truthy(c) => js_to_number(c),
        _ => Ok(0.0),
    }
}

/// `appendSearchCitations(searchResults, model)` — `searchResults` is
/// the JS array (typed `&[Value]`); `length === 0` or a `search-silent`
/// model short-circuit to `""`. Errors are the JS `TypeError` messages
/// for nullish elements / non-coercible `cite_index`.
pub fn append_search_citations(
    search_results: &[Value],
    model: &str,
) -> Result<String, String> {
    if search_results.is_empty() {
        return Ok(String::new());
    }
    if lowered(model).contains("search-silent") {
        return Ok(String::new());
    }

    // `.filter(r => r.cite_index)` — member access throws on nullish r;
    // primitives yield undefined → falsy → dropped.
    let mut kept: Vec<&Value> = Vec::new();
    for r in search_results {
        if r.is_null() {
            return Err("Cannot read properties of null (reading 'cite_index')".into());
        }
        if is_undefined(r) {
            return Err(
                "Cannot read properties of undefined (reading 'cite_index')".into(),
            );
        }
        // `r.cite_index` — primitives, $num/$bigint markers and arrays
        // all yield JS `undefined` here → falsy → dropped.
        let ci = member(r, "cite_index");
        if ci.is_some_and(js_truthy) {
            kept.push(r);
        }
    }

    // `.sort((a,b) => (a.cite_index||0) - (b.cite_index||0))` — V8
    // treats a NaN comparator result as Equal; Rust's stable sort then
    // preserves input order for NaN-keyed elements (verified against
    // the recorded corpus, which contains NaN `cite_index` cases).
    let mut keyed: Vec<(f64, &Value)> = Vec::with_capacity(kept.len());
    for r in kept {
        keyed.push((cite_index_num(r)?, r));
    }
    keyed.sort_by(|a, b| {
        let d = a.0 - b.0;
        if d.is_nan() {
            std::cmp::Ordering::Equal
        } else {
            d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
        }
    });

    // `.map(r => `[${r.cite_index}]: [${r.title}](${r.url})`)` —
    // missing members are JS `undefined` → literal "undefined".
    let mut lines = Vec::with_capacity(keyed.len());
    for (_, r) in keyed {
        let field = |key: &str| -> Value {
            member(r, key).cloned().unwrap_or_else(|| {
                serde_json::json!({ "$undefined": true })
            })
        };
        lines.push(format!(
            "[{}]: [{}]({})",
            template_string(&field("cite_index"))?,
            template_string(&field("title"))?,
            template_string(&field("url"))?,
        ));
    }
    Ok(lines.join("\n"))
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
