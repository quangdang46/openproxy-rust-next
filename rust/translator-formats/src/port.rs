//! The Rust port of `open-sse/translator/formats.js`.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Single-key marker key of a JS value that JSON cannot express
/// (`{"$utf16": …}`, `{"$buffer": …}`, …); `None` for plain objects.
fn marker(v: &Value) -> Option<&str> {
    const K: [&str; 10] = [
        "$undefined",
        "$utf16",
        "$num",
        "$bigint",
        "$date",
        "$bytes",
        "$buffer",
        "$map",
        "$set",
        "$object",
    ];
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    let k = o.keys().next()?.as_str();
    K.contains(&k).then_some(k)
}

/// UTF-16 code-unit substring search (`String.prototype.includes`).
fn str_includes(v: &Value, needle: &str) -> bool {
    let n: Vec<u16> = needle.encode_utf16().collect();
    let Some(h) = js_bridge::js::string_units(v) else {
        return false; // INFALLIBLE: callers only pass string values here
    };
    n.is_empty() || (n.len() <= h.len() && h.windows(n.len()).any(|w| w == n))
}

/// `pathname.includes(needle)` for whatever JS value `pathname` is:
/// strings substring-search, arrays SameValueZero-search for the string
/// element, Uint8Array returns false for a string needle, Buffer byte-searches,
/// null/undefined throw on property access, everything else has no `includes`.
fn includes(pathname: &Value, needle: &str) -> Result<bool, String> {
    const NO_METHOD: &str = "TypeError: pathname.includes is not a function";
    if marker(pathname) == Some("$undefined") {
        return Err("TypeError: Cannot read properties of undefined (reading 'includes')".into());
    }
    match pathname {
        Value::Null => Err("TypeError: Cannot read properties of null (reading 'includes')".into()),
        Value::String(_) => Ok(str_includes(pathname, needle)),
        Value::Array(items) => {
            let n: Vec<u16> = needle.encode_utf16().collect();
            Ok(items
                .iter()
                .any(|e| js_bridge::js::string_units(e).is_some_and(|u| u == n)))
        }
        Value::Object(_) => match marker(pathname) {
            Some("$utf16") => Ok(str_includes(pathname, needle)),
            Some("$bytes") => Ok(false), // Uint8Array: number elements never match a string
            Some("$buffer") => {
                // Buffer.prototype.includes(string): UTF-8 byte substring.
                let b = &pathname["$buffer"];
                let bytes: Vec<u8> = b
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok()))
                            .collect()
                    })
                    .unwrap_or_default();
                let n = needle.as_bytes();
                Ok(n.is_empty() || bytes.windows(n.len()).any(|w| w == n))
            }
            _ => Err(NO_METHOD.into()),
        },
        _ => Err(NO_METHOD.into()),
    }
}

/// `body?.input` — undefined for null/undefined, primitives and non-plain
/// objects (markers decode to Map/Set/string/…); plain objects look up `input`.
fn body_input(body: &Value) -> Option<&Value> {
    match body {
        Value::Object(o) if marker(body).is_none() => o.get("input"),
        _ => None,
    }
}

/// Port of `detectFormatByEndpoint` (`open-sse/translator/formats.js:22`).
pub fn detect_format_by_endpoint(
    pathname: serde_json::Value,
    body: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if includes(&pathname, "/v1/responses")? {
        return Ok(Value::String("openai-responses".into()));
    }
    if includes(&pathname, "/v1/messages")? {
        return Ok(Value::String("claude".into()));
    }
    if includes(&pathname, "/v1/chat/completions")?
        && matches!(body_input(&body), Some(Value::Array(_)))
    {
        return Ok(Value::String("openai".into()));
    }
    Ok(Value::Null)
}
