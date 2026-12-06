//! The Rust port of `open-sse/utils/tagBlocks.js`.
//!
//! `findTagBlocks(text, openTag, closeTag)` scans `text` for `open ... close`
//! regex pairs. The regexes cross the bridge only as data: the JS side reads
//! `.source`/`.flags` off whatever it is given (`new RegExp(re.source, ...)`),
//! so a plain `{source, flags}` object drives the real code path, and anything
//! else produces the same TypeError the original raises.
//!
//! Known approximations (documented, unreachable through recorded cases):
//! - JS regex syntax is a superset of the `regex` crate's (no look-around,
//!   backreferences, named-group branch reset, etc.). A pattern the crate
//!   rejects surfaces as a `SyntaxError` where V8 might accept it.
//! - `.`/`[^x]` match a Rust char (code point); JS without the `u` flag
//!   matches a UTF-16 code unit, so astral characters can differ.
//! - UTF-16 lone surrogates in `text` are lossy-converted for matching;
//!   `inner` slices still go through `js::utf16_string` so results are exact.

#![forbid(unsafe_code)]

use js_bridge::js;
use js_bridge::utf16;
use serde_json::{Map, Value};

/// JS property read `v[key]` for the keys this unit touches (`source`,
/// `flags`, `includes`). Mirrors V8's error strings.
fn js_get<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if js::is_undefined(v) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ));
    }
    match v {
        Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        )),
        // String/number/boolean primitives box to wrappers without these keys.
        Value::String(_) | Value::Number(_) | Value::Bool(_) => Ok(None),
        Value::Array(_) | Value::Object(_) => Ok(v.get(key)),
    }
}

/// JS `ToString(v)` for the values `new RegExp` / `String.prototype.includes`
/// / template literals see here. Marker objects unwrap to their JS value's
/// string form where it matters (`$utf16` → the string itself).
fn js_to_string(v: &Value) -> Result<String, String> {
    if let Some(units) = js::string_units(v) {
        // Lone surrogates become U+FFFD here; matching-only path.
        return Ok(utf16::slice(&units, 0, units.len()));
    }
    Ok(match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(_) => js::as_number(v)
            .map(js::number_to_string)
            .unwrap_or_else(|| "NaN".to_string()),
        Value::String(s) => s.clone(),
        Value::Array(items) => {
            // Array.prototype.toString → join(','); null/undefined → "".
            let mut parts = Vec::with_capacity(items.len());
            for item in items {
                if item.is_null() || js::is_undefined(item) {
                    parts.push(String::new());
                } else {
                    parts.push(js_to_string(item)?);
                }
            }
            parts.join(",")
        }
        Value::Object(o) => {
            if let Some(n) = o.get("$num").and_then(|x| x.as_str()) {
                // {"$num": "NaN"|"Infinity"|"-Infinity"|"-0"} → the number's string.
                match n {
                    "NaN" => "NaN".to_string(),
                    "Infinity" => "Infinity".to_string(),
                    "-Infinity" => "-Infinity".to_string(),
                    "-0" => "0".to_string(),
                    other => other.to_string(),
                }
            } else if let Some(b) = o.get("$bigint").and_then(|x| x.as_str()) {
                b.to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    })
}

/// `re.flags.includes("g")` — the only `includes` call in the unit. Strings
/// do substring search; arrays do strict-element search (Array.prototype).
/// Anything else has no callable `includes` → the TypeError V8 raises.
fn flags_has_g(flags: Option<&Value>) -> Result<bool, String> {
    let Some(f) = flags else {
        return Err("TypeError: Cannot read properties of undefined (reading 'includes')".into());
    };
    if js::is_undefined(f) {
        return Err("TypeError: Cannot read properties of undefined (reading 'includes')".into());
    }
    if f.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'includes')".into());
    }
    if let Some(units) = js::string_units(f) {
        let s = utf16::slice(&units, 0, units.len());
        return Ok(s.contains('g'));
    }
    if let Value::Array(items) = f {
        return Ok(items.iter().any(|x| x.as_str() == Some("g")));
    }
    Err("TypeError: re.flags.includes is not a function".into())
}

/// JS `new RegExp(source, flags)` flag validation + compilation to the
/// `regex` crate. Returns the compiled regex and whether `y` (sticky) is set.
fn compile_regex(
    source: Option<&Value>,
    flags_v: Option<&Value>,
    has_g: bool,
) -> Result<(regex::Regex, bool), String> {
    // `${re.flags}g` when 'g' is absent; `re.flags` verbatim otherwise — either
    // way the RegExp constructor ToStrings it.
    let mut flags = flags_v.map(js_to_string).transpose()?.unwrap_or_default();
    if !has_g {
        flags.push('g');
    }
    // new RegExp validates flags: unique chars from "dgimsuvy", u/v exclusive.
    let mut seen = [false; 128];
    let (mut has_u, mut has_v) = (false, false);
    for c in flags.chars() {
        match c {
            'd' | 'g' | 'i' | 'm' | 's' | 'y' => {
                let i = c as usize;
                if seen[i] {
                    return Err(format!(
                        "SyntaxError: Invalid flags supplied to RegExp constructor '{flags}'"
                    ));
                }
                seen[i] = true;
            }
            'u' => {
                if has_u || has_v {
                    return Err(format!(
                        "SyntaxError: Invalid flags supplied to RegExp constructor '{flags}'"
                    ));
                }
                has_u = true;
            }
            'v' => {
                if has_u || has_v {
                    return Err(format!(
                        "SyntaxError: Invalid flags supplied to RegExp constructor '{flags}'"
                    ));
                }
                has_v = true;
            }
            _ => {
                return Err(format!(
                    "SyntaxError: Invalid flags supplied to RegExp constructor '{flags}'"
                ));
            }
        }
    }
    // new RegExp(undefined, f) → /(?:)/f ; null → /null/f via ToString.
    let pattern = match source {
        None => "(?:)".to_string(),
        Some(v) if js::is_undefined(v) => "(?:)".to_string(),
        Some(v) => js_to_string(v)?,
    };
    let mut b = regex::RegexBuilder::new(&pattern);
    b.case_insensitive(flags.contains('i'))
        .multi_line(flags.contains('m'))
        .dot_matches_new_line(flags.contains('s'))
        // The regex crate is unicode-aware by default; JS `u`/`v` refine
        // class/escape semantics that cannot be expressed here (see header).
        .unicode(true);
    let re = b
        .build()
        .map_err(|e| format!("SyntaxError: Invalid regular expression: /{pattern}/{flags}: {e}"))?;
    Ok((re, flags.contains('y')))
}

/// One `re.exec(text)` step. `pos` is a UTF-16 offset into the coerced search
/// string; returns the match's UTF-16 `(start, end)`.
fn js_exec(
    re: &regex::Regex,
    sticky: bool,
    text: &str,
    units_len: usize,
    pos: usize,
) -> Option<(usize, usize)> {
    if pos > units_len {
        return None;
    }
    let byte = utf16::byte_offset(text, pos);
    if byte > text.len() {
        return None;
    }
    let m = if sticky {
        re.find_at(text, byte).filter(|m| m.start() == byte)
    } else {
        re.find_at(text, byte)
    }?;
    Some((
        utf16::utf16_offset(text, m.start()),
        utf16::utf16_offset(text, m.end()),
    ))
}

/// Port of `findTagBlocks` (`open-sse/utils/tagBlocks.js:13`).
pub fn find_tag_blocks(
    text: serde_json::Value,
    open_tag: serde_json::Value,
    close_tag: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // globalCopy(openTag): `new RegExp(re.source, re.flags.includes("g") ? re.flags : `${re.flags}g`)`
    // — `re.source` is read before the flags ternary, so a null/undefined
    // regex errors on 'source' first.
    let (open_re, open_sticky) = {
        let source = js_get(&open_tag, "source")?;
        let flags = js_get(&open_tag, "flags")?;
        // flags.includes runs inside the ternary — after `source`.
        let has_g = flags_has_g(flags)?;
        compile_regex(source, flags, has_g)?
    };
    let (close_re, close_sticky) = {
        let source = js_get(&close_tag, "source")?;
        let flags = js_get(&close_tag, "flags")?;
        let has_g = flags_has_g(flags)?;
        compile_regex(source, flags, has_g)?
    };

    // RegExp.prototype.exec coerces its argument with ToString; the match
    // indices are UTF-16 offsets into THAT string. `text.slice` below, though,
    // runs on the original argument — only strings (and arrays, via
    // Array.prototype.slice) get that far without a TypeError.
    let search = js_to_string(&text)?;
    let search_units_len = search.encode_utf16().count();
    // The original string's units, for `text.slice` — present only when `text`
    // really is a JS string (plain or $utf16-marked).
    let text_units = js::string_units(&text);

    let mut blocks: Vec<Value> = Vec::new();
    let mut position = 0usize;
    while let Some((open_start, open_end)) =
        js_exec(&open_re, open_sticky, &search, search_units_len, position)
    {
        // innerStart = opening.index + opening[0].length (UTF-16 units).
        let inner_start = open_end;
        let Some((close_start, close_end)) = js_exec(
            &close_re,
            close_sticky,
            &search,
            search_units_len,
            inner_start,
        ) else {
            break;
        };
        let end = close_end;
        // text.slice(innerStart, closing.index) — runs on the original arg.
        let inner = match &text_units {
            Some(units) => js::utf16_string(utf16::slice_units(units, inner_start, close_start)),
            None => match &text {
                Value::Null => {
                    return Err(
                        "TypeError: Cannot read properties of null (reading 'slice')".into(),
                    );
                }
                v if js::is_undefined(v) => {
                    return Err(
                        "TypeError: Cannot read properties of undefined (reading 'slice')".into(),
                    );
                }
                Value::Array(items) => {
                    // Array.prototype.slice(start, end) on the raw elements.
                    let s = inner_start.min(items.len());
                    let e = close_start.min(items.len()).max(s);
                    Value::Array(items[s..e].to_vec())
                }
                _ => return Err("TypeError: text.slice is not a function".into()),
            },
        };
        let mut obj = Map::new();
        obj.insert("start".to_string(), js::number(open_start as f64));
        obj.insert("end".to_string(), js::number(end as f64));
        obj.insert("inner".to_string(), inner);
        blocks.push(Value::Object(obj));
        position = end;
    }
    Ok(Value::Array(blocks))
}
