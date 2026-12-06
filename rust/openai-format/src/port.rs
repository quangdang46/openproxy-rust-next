//! The Rust port of `js/9router/open-sse/translator/formats/openai.js`.
//!
//! `filterToOpenAIFormat` mutates `body` in place and returns it; over the
//! wire the returned value IS the mutated clone, which matches every caller
//! (`result = filterToOpenAIFormat(result, …)`).

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

// ── JS value helpers ─────────────────────────────────────────────────────────

const KNOWN_MARKERS: [&str; 9] = [
    "$undefined",
    "$utf16",
    "$num",
    "$bigint",
    "$date",
    "$bytes",
    "$buffer",
    "$map",
    "$set",
];

fn marker(v: &Value) -> Option<(&str, &Value)> {
    if let Value::Object(m) = v
        && m.len() == 1
    {
        let (k, val) = m.iter().next().unwrap();
        if KNOWN_MARKERS.contains(&k.as_str()) {
            return Some((k.as_str(), val));
        }
    }
    None
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => match marker(v) {
            Some(("$undefined", _)) => "undefined",
            Some(("$num", _)) => "number",
            Some(("$utf16", _)) => "string",
            Some(("$bigint", _)) => "bigint",
            _ => "object",
        },
    }
}

fn js_truthy(v: &Value) -> bool {
    match js_typeof(v) {
        "undefined" => false,
        "object" => v != &Value::Null,
        "boolean" => v == &Value::Bool(true),
        "number" => match marker(v) {
            Some(("$num", _)) => js_bridge::js::as_number(v)
                .map(|f| f != 0.0 && !f.is_nan())
                .unwrap_or(false),
            _ => v.as_f64().map(|f| f != 0.0 && !f.is_nan()).unwrap_or(false),
        },
        "string" => !string_units_of(v).is_empty(),
        "bigint" => match marker(v) {
            Some(("$bigint", n)) => n.as_str().map(|s| s != "0").unwrap_or(true),
            _ => true,
        },
        _ => true,
    }
}

fn string_units_of(v: &Value) -> Vec<u16> {
    match marker(v) {
        Some(("$utf16", u)) => u
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_f64().map(|f| f as u16))
                    .collect()
            })
            .unwrap_or_default(),
        _ => js_bridge::js::string_units(v).unwrap_or_default(),
    }
}

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn val_of(u: &[u16]) -> Value {
    js_bridge::js::utf16_string(u)
}

fn val_of_str(s: &str) -> Value {
    val_of(&u16s(s))
}

/// JS property read `v[key]`: throws TypeError on null/undefined; primitives
/// box (named props absent over the wire); objects/arrays look up own props.
fn js_prop_read<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match js_typeof(v) {
        "undefined" => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        )),
        "object" if v == &Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        )),
        "object" => {
            if let Value::Object(m) = v {
                if marker(v).map(|m| m.0) == Some("$map") {
                    return Ok(None); // JS Map has no string-keyed props
                }
                Ok(m.get(key))
            } else {
                Ok(None) // arrays: no such own prop over the wire
            }
        }
        _ => Ok(None), // primitives box; named props absent
    }
}

/// JS `String(value)` — full ToPrimitive→ToString for the wire domain.
/// `$date` renders V8's Date.toString shape in UTC (the host zone name is
/// not reproducible without ICU data — same approximation as
/// responsesapi-rs; recorded host-TZ outputs are inherently non-portable).
fn js_to_string(v: &Value) -> Result<Vec<u16>, String> {
    match js_typeof(v) {
        "undefined" => Ok(u16s("undefined")),
        "object" => {
            if v == &Value::Null {
                return Ok(u16s("null"));
            }
            match marker(v) {
                Some(("$num", _)) => Ok(js_bridge::js::string_units(v).unwrap_or_default()),
                Some(("$utf16", _)) | Some(("$bigint", _)) => Ok(string_units_of(v)),
                Some(("$date", _)) => js_date_to_string(v),
                Some(("$map", _)) => Ok(u16s("[object Map]")),
                Some(("$set", _)) => Ok(u16s("[object Set]")),
                Some(("$bytes", b)) => {
                    // Uint8Array.prototype.toString → Array join(",")
                    let mut parts: Vec<Vec<u16>> = Vec::new();
                    if let Some(a) = b.as_array() {
                        for item in a {
                            parts.push(js_to_string(item)?);
                        }
                    }
                    Ok(join_units(&parts))
                }
                Some(("$buffer", b)) => {
                    // Buffer.prototype.toString() → utf8 with U+FFFD
                    let bytes: Vec<u8> = b
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_u64().map(|n| n as u8))
                                .collect()
                        })
                        .unwrap_or_default();
                    Ok(u16s(&String::from_utf8_lossy(&bytes)))
                }
                _ => {
                    if let Value::Array(a) = v {
                        // Array.prototype.toString → join(","), nullish → ""
                        let mut parts: Vec<Vec<u16>> = Vec::new();
                        for item in a {
                            if loose_nullish(item) {
                                parts.push(Vec::new());
                            } else {
                                parts.push(js_to_string(item)?);
                            }
                        }
                        Ok(join_units(&parts))
                    } else {
                        Ok(u16s("[object Object]"))
                    }
                }
            }
        }
        "boolean" => Ok(u16s(if v == &Value::Bool(true) {
            "true"
        } else {
            "false"
        })),
        "number" => {
            let f = match marker(v) {
                Some(("$num", _)) => js_bridge::js::as_number(v).unwrap_or(f64::NAN),
                _ => v.as_f64().unwrap_or(f64::NAN),
            };
            Ok(u16s(&js_bridge::js::number_to_string(f)))
        }
        "string" => Ok(string_units_of(v)),
        "bigint" => {
            if let Some(("$bigint", n)) = marker(v)
                && let Some(s) = n.as_str()
            {
                return Ok(u16s(s));
            }
            Ok(string_units_of(v))
        }
        _ => Err("TypeError: Cannot convert object to primitive value".into()),
    }
}

fn join_units(parts: &[Vec<u16>]) -> Vec<u16> {
    let mut out = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            out.push(b',' as u16);
        }
        out.extend(p.iter().copied());
    }
    out
}

/// `String(date)` — V8 renders the host zone; approximated in UTC (same
/// documented UNKNOWN as responsesapi-rs `v8_date_to_string_utc`).
fn js_date_to_string(v: &Value) -> Result<Vec<u16>, String> {
    if let Some(("$date", d)) = marker(v)
        && let Some(s) = d.as_str()
    {
        if s == "Invalid" {
            return Ok(u16s("Invalid Date"));
        }
        return Ok(u16s(&v8_date_to_string_utc(s)));
    }
    Ok(u16s("Invalid Date"))
}

fn v8_date_to_string_utc(iso: &str) -> String {
    let b = iso.as_bytes();
    if b.len() < 20 {
        return iso.to_string();
    }
    let y: i32 = iso[0..4].parse().unwrap_or(0);
    let mo: u32 = iso[5..7].parse().unwrap_or(1);
    let d: u32 = iso[8..10].parse().unwrap_or(1);
    let h: u32 = iso[11..13].parse().unwrap_or(0);
    let mi: u32 = iso[14..16].parse().unwrap_or(0);
    let se: u32 = iso[17..19].parse().unwrap_or(0);
    let days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mut days_since_epoch: i64 = 0;
    for yy in 1970..y {
        days_since_epoch += if (yy % 4 == 0 && yy % 100 != 0) || yy % 400 == 0 {
            366
        } else {
            365
        };
    }
    for m in 1..mo {
        days_since_epoch += days[(m - 1) as usize] as i64;
        if m == 2 && leap {
            days_since_epoch += 1;
        }
    }
    days_since_epoch += (d - 1) as i64;
    let wd = (days_since_epoch + 4).rem_euclid(7); // 0=Sun
    let wd_names = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let mo_names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:02} {} {:02}:{:02}:{:02} GMT+0000 (Coordinated Universal Time)",
        wd_names[wd as usize],
        mo_names[(mo - 1) as usize],
        d,
        y,
        h,
        mi,
        se
    )
}

/// JS `String.prototype.trim` on UTF-16 units (ECMAScript WhiteSpace +
/// LineTerminator set).
fn js_trim_units(u: &[u16]) -> Vec<u16> {
    fn is_js_ws(c: u16) -> bool {
        matches!(
            c,
            0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029
                | 0x202F | 0x205F | 0x3000 | 0xFEFF
        )
    }
    let mut s = 0usize;
    let mut e = u.len();
    while s < e && is_js_ws(u[s]) {
        s += 1;
    }
    while e > s && is_js_ws(u[e - 1]) {
        e -= 1;
    }
    u[s..e].to_vec()
}

/// `b.text?.trim()` inside the keep-filter: only evaluated when
/// `b.type === "text"`. Err when text is non-string non-nullish.
fn text_trim_nonempty(b: &Value) -> Result<bool, String> {
    let Some(t) = js_prop_read(b, "text")? else {
        return Ok(false);
    };
    if loose_nullish(t) {
        return Ok(false);
    }
    if js_typeof(t) != "string" {
        return Err("TypeError: b.text?.trim is not a function".into());
    }
    Ok(!js_trim_units(&string_units_of(t)).is_empty())
}

fn loose_nullish(v: &Value) -> bool {
    v == &Value::Null || js_typeof(v) == "undefined"
}

/// `obj[key] = value` — preserve_order keeps existing key positions.
fn js_set(m: &mut Map<String, Value>, k: &str, v: Value) {
    m.insert(k.to_string(), v);
}

const VALID_OPENAI_CONTENT_TYPES: [&str; 6] = [
    "text",
    "image_url",
    "image",
    "input_audio",
    "audio_url",
    "file",
];

fn is_content_type(t: Option<&Value>) -> bool {
    match t {
        Some(v) if js_typeof(v) == "string" => {
            let u = string_units_of(v);
            VALID_OPENAI_CONTENT_TYPES.iter().any(|c| u == u16s(c))
        }
        _ => false,
    }
}

fn type_is(t: Option<&Value>, s: &str) -> bool {
    match t {
        Some(v) if js_typeof(v) == "string" => string_units_of(v) == u16s(s),
        _ => false,
    }
}

/// `const { signature, cache_control, ...rest } = block; return
/// keepCache && cache_control ? { ...rest, cache_control } : rest;`
/// — signature and cache_control are always destructured out; cache_control
/// is re-appended LAST only when keepCache && truthy(cache_control).
fn strip_block(block: &Value, keep_cache: bool) -> Result<Value, String> {
    // destructuring binds `signature` first — null/undefined throw here,
    // before `cache_control` is ever read.
    match js_typeof(block) {
        "undefined" => {
            return Err(
                "TypeError: Cannot destructure property 'signature' of 'block' as it is undefined"
                    .into(),
            );
        }
        "object" if block == &Value::Null => {
            return Err(
                "TypeError: Cannot destructure property 'signature' of 'block' as it is null"
                    .into(),
            );
        }
        _ => {}
    }
    let cc = js_prop_read(block, "cache_control")?.cloned();
    let reappend = keep_cache && cc.as_ref().map(js_truthy).unwrap_or(false);

    let mut out = match js_typeof(block) {
        "object" => {
            let mut m = Map::new();
            match block {
                Value::Object(src) => {
                    for (k, v) in src {
                        if k == "signature" || k == "cache_control" {
                            continue;
                        }
                        m.insert(k.clone(), v.clone());
                    }
                }
                Value::Array(a) => {
                    for (i, v) in a.iter().enumerate() {
                        let k = i.to_string();
                        if k == "signature" || k == "cache_control" {
                            continue;
                        }
                        m.insert(k, v.clone());
                    }
                }
                _ => {}
            }
            m
        }
        "string" => {
            // rest of a string primitive → own enumerable index props
            let u = string_units_of(block);
            let mut m = Map::new();
            for (i, &c) in u.iter().enumerate() {
                let k = i.to_string();
                if k == "signature" || k == "cache_control" {
                    continue;
                }
                m.insert(k, val_of(&[c]));
            }
            m
        }
        _ => Map::new(),
    };
    if reappend {
        js_set(&mut out, "cache_control", cc.unwrap_or(Value::Null));
    }
    Ok(Value::Object(out))
}

/// `{ ...msg, [key]: val }` for the object/array/string spread domain.
fn spread_with(msg: &Value, key: &str, val: Value) -> Value {
    let mut m = match msg {
        Value::Object(o) => o.clone(),
        Value::Array(a) => {
            let mut mm = Map::new();
            for (i, v) in a.iter().enumerate() {
                mm.insert(i.to_string(), v.clone());
            }
            mm
        }
        Value::String(_) => {
            let mut mm = Map::new();
            for (i, u) in string_units_of(msg).iter().enumerate() {
                mm.insert(i.to_string(), val_of(&[*u]));
            }
            mm
        }
        _ => Map::new(),
    };
    js_set(&mut m, key, val);
    Value::Object(m)
}

fn default_parameters() -> Value {
    let mut p = Map::new();
    js_set(&mut p, "type", val_of_str("object"));
    js_set(&mut p, "properties", Value::Object(Map::new()));
    Value::Object(p)
}

/// Port of `filterToOpenAIFormat` (`openai.js:10`).
/// `opts` arrives as a plain `Value` (not `Option`) so explicit `null`
/// stays distinguishable from `undefined`: JS `opts = {}` defaults only on
/// undefined; `null.preserveCacheControl` throws.
pub fn filter_to_open_ai_format(body: Value, opts: Value) -> Result<Value, String> {
    // if (!body.messages || !Array.isArray(body.messages)) return body
    let msgs_v = js_prop_read(&body, "messages")?.cloned();
    let proceed = match &msgs_v {
        Some(v) => js_truthy(v) && matches!(v, Value::Array(_)),
        None => false,
    };
    if !proceed {
        return Ok(body);
    }
    let Value::Array(orig_msgs) = msgs_v.unwrap_or(Value::Array(vec![])) else {
        return Ok(body);
    };

    // opts = {} applies to undefined only; null stays null and throws on
    // .preserveCacheControl below.
    let opts_v = if js_typeof(&opts) == "undefined" {
        Value::Object(Map::new())
    } else {
        opts
    };
    let keep_cache = js_prop_read(&opts_v, "preserveCacheControl")?
        .map(js_truthy)
        .unwrap_or(false);

    // ── pass 1: normalize each message ──
    let mut mapped: Vec<Value> = Vec::with_capacity(orig_msgs.len());
    for msg in &orig_msgs {
        // developer → system (msg reassigned, then falls through to the
        // same tool/assistant/content checks with role === "system")
        let mut cur = msg.clone();
        if type_is(js_prop_read(&cur, "role")?, "developer") {
            cur = spread_with(&cur, "role", val_of_str("system"));
        }
        let role = js_prop_read(&cur, "role")?;
        if type_is(role, "tool") {
            mapped.push(cur);
            continue;
        }
        if type_is(role, "assistant") {
            let tc = js_prop_read(&cur, "tool_calls")?;
            if tc.map(js_truthy).unwrap_or(false) {
                mapped.push(cur);
                continue;
            }
        }
        let content = js_prop_read(&cur, "content")?.cloned();
        if content
            .as_ref()
            .map(|c| js_typeof(c) == "string")
            .unwrap_or(false)
        {
            mapped.push(cur);
            continue;
        }
        if let Some(Value::Array(parts)) = content {
            let mut filtered: Vec<Value> = Vec::new();
            for block in &parts {
                let bt = js_prop_read(block, "type")?;
                if type_is(bt, "thinking") || type_is(bt, "redacted_thinking") {
                    continue;
                }
                if is_content_type(bt) {
                    filtered.push(strip_block(block, keep_cache)?);
                } else if type_is(bt, "tool_use") {
                    continue;
                } else if type_is(bt, "tool_result") {
                    filtered.push(strip_block(block, keep_cache)?);
                }
                // other block types dropped silently
            }
            if filtered.is_empty() {
                let mut t = Map::new();
                js_set(&mut t, "type", val_of_str("text"));
                js_set(&mut t, "text", val_of_str(""));
                filtered.push(Value::Object(t));
            }
            mapped.push(spread_with(&cur, "content", Value::Array(filtered)));
            continue;
        }
        mapped.push(cur);
    }

    // ── pass 2: drop empty-text messages ──
    let mut kept: Vec<Value> = Vec::new();
    for msg in mapped {
        let role = js_prop_read(&msg, "role")?;
        if type_is(role, "tool") {
            kept.push(msg);
            continue;
        }
        if type_is(role, "assistant") {
            let tc = js_prop_read(&msg, "tool_calls")?;
            if tc.map(js_truthy).unwrap_or(false) {
                kept.push(msg);
                continue;
            }
        }
        let keep = match js_prop_read(&msg, "content")? {
            Some(c) if js_typeof(c) == "string" => !js_trim_units(&string_units_of(c)).is_empty(),
            Some(Value::Array(parts)) => {
                let mut any = false;
                for b in parts {
                    let bt = js_prop_read(b, "type")?;
                    let is_text = type_is(bt, "text");
                    if (is_text && text_trim_nonempty(b)?) || !is_text {
                        any = true;
                        break;
                    }
                }
                any
            }
            _ => true,
        };
        if keep {
            kept.push(msg);
        }
    }

    // tools / tool_choice are read from the original body — pass 1 only
    // replaced `messages`, so these are identical either way.
    let tools_v = js_prop_read(&body, "tools")?.cloned();
    let tc_v = js_prop_read(&body, "tool_choice")?.cloned();

    // ── mutate body: messages, tools, tool_choice ──
    let Value::Object(mut bm) = body else {
        // unreachable: only objects carry a messages array prop
        return Ok(Value::Object(Map::new()));
    };
    js_set(&mut bm, "messages", Value::Array(kept));

    if let Some(tv) = tools_v
        && js_truthy(&tv)
        && let Value::Array(titems) = tv
    {
        if titems.is_empty() {
            bm.shift_remove("tools");
        } else {
            let mut flat: Vec<Value> = Vec::new();
            for tool in &titems {
                let ttype = js_prop_read(tool, "type")?;
                let tfunc = js_prop_read(tool, "function")?;
                if type_is(ttype, "function") && tfunc.map(js_truthy).unwrap_or(false) {
                    flat.push(tool.clone());
                    continue;
                }
                let name = js_prop_read(tool, "name")?.cloned();
                let input_schema = js_prop_read(tool, "input_schema")?;
                let description = js_prop_read(tool, "description")?;
                let name_truthy = name.as_ref().map(js_truthy).unwrap_or(false);
                let schema_or_desc = input_schema.map(js_truthy).unwrap_or(false)
                    || description.map(js_truthy).unwrap_or(false);
                if name_truthy && schema_or_desc {
                    let desc_src = match description {
                        Some(d) if js_truthy(d) => d.clone(),
                        _ => val_of_str(""),
                    };
                    let desc_units = js_to_string(&desc_src)?;
                    let params = match input_schema {
                        Some(s) if js_truthy(s) => s.clone(),
                        _ => default_parameters(),
                    };
                    let mut f = Map::new();
                    js_set(&mut f, "name", name.unwrap_or(Value::Null));
                    js_set(&mut f, "description", val_of(&desc_units));
                    js_set(&mut f, "parameters", params);
                    let mut t = Map::new();
                    js_set(&mut t, "type", val_of_str("function"));
                    js_set(&mut t, "function", Value::Object(f));
                    flat.push(Value::Object(t));
                    continue;
                }
                let fdecls = js_prop_read(tool, "functionDeclarations")?;
                if let Some(fv) = fdecls
                    && js_truthy(fv)
                    && let Value::Array(fns) = fv
                {
                    for fn_ in fns {
                        let fname = js_prop_read(fn_, "name")?.cloned();
                        let fdesc = js_prop_read(fn_, "description")?;
                        let fparams = js_prop_read(fn_, "parameters")?;
                        let desc_src = match fdesc {
                            Some(d) if js_truthy(d) => d.clone(),
                            _ => val_of_str(""),
                        };
                        let desc_units = js_to_string(&desc_src)?;
                        let params = match fparams {
                            Some(s) if js_truthy(s) => s.clone(),
                            _ => default_parameters(),
                        };
                        let mut f = Map::new();
                        js_set(&mut f, "name", fname.unwrap_or(Value::Null));
                        js_set(&mut f, "description", val_of(&desc_units));
                        js_set(&mut f, "parameters", params);
                        let mut t = Map::new();
                        js_set(&mut t, "type", val_of_str("function"));
                        js_set(&mut t, "function", Value::Object(f));
                        flat.push(Value::Object(t));
                    }
                    continue;
                }
                flat.push(tool.clone());
            }
            js_set(&mut bm, "tools", Value::Array(flat));
        }
    }

    // tool_choice normalization
    if let Some(tc) = tc_v
        && js_truthy(&tc)
        && js_typeof(&tc) == "object"
    {
        let ctype = js_prop_read(&tc, "type")?;
        if type_is(ctype, "auto") {
            js_set(&mut bm, "tool_choice", val_of_str("auto"));
        } else if type_is(ctype, "any") {
            js_set(&mut bm, "tool_choice", val_of_str("required"));
        } else if type_is(ctype, "tool") {
            let cname = js_prop_read(&tc, "name")?.cloned();
            if cname.as_ref().map(js_truthy).unwrap_or(false) {
                let mut f = Map::new();
                js_set(&mut f, "name", cname.unwrap_or(Value::Null));
                let mut t = Map::new();
                js_set(&mut t, "type", val_of_str("function"));
                js_set(&mut t, "function", Value::Object(f));
                js_set(&mut bm, "tool_choice", Value::Object(t));
            }
        }
    }

    Ok(Value::Object(bm))
}
