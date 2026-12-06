//! Pure helpers ported from `src/app/api/v1/audio/voices/route.js`
//! (`PROVIDER_API` URL building, the provider guard, and the voice-row
//! mapping); the upstream fetch/listTtsVoices IO and `Response` stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `PROVIDER_API` keys (`route.js:5-11`).
pub fn provider_api_keys() -> [&'static str; 5] {
    ["elevenlabs", "deepgram", "inworld", "edge-tts", "local-device"]
}

/// Providers with a dedicated voices endpoint (`route.js:6-8`).
pub fn is_valid_provider(provider: &str) -> bool {
    provider_api_keys().contains(&provider)
}

/// `PROVIDER_API[provider](origin)` (`route.js:5-11`).
pub fn provider_url(provider: &str, origin: &str) -> Option<String> {
    Some(match provider {
        "elevenlabs" => format!("{origin}/api/media-providers/tts/elevenlabs/voices"),
        "deepgram" => format!("{origin}/api/media-providers/tts/deepgram/voices"),
        "inworld" => format!("{origin}/api/media-providers/tts/inworld/voices"),
        "edge-tts" => format!("{origin}/api/media-providers/tts/voices?provider=edge-tts"),
        "local-device" => format!("{origin}/api/media-providers/tts/voices?provider=local-device"),
        _ => return None,
    })
}

/// Appends `lang` like `route.js:41`: `&lang=...` when the base URL
/// already has a query string, else `?lang=...`. The lang value is
/// percent-encoded by the caller (see `encodeURIComponent` at
/// `route.js:41`); an empty/absent lang returns the base URL.
pub fn url_with_lang(base_url: &str, lang: Option<&str>) -> String {
    match lang {
        Some(l) if !l.is_empty() => {
            let sep = if base_url.contains('?') { "&" } else { "?" };
            format!("{base_url}{sep}lang={l}")
        }
        _ => base_url.to_string(),
    }
}

/// `encodeURIComponent` (`route.js:41`) for the ASCII lang codes this
/// endpoint receives; reserved characters are percent-encoded UTF-8.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for &b in value.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Error body for the provider guard (`route.js:29`): lists every
/// `PROVIDER_API` key joined with ", ".
pub fn provider_error_body() -> Value {
    json!({
        "error": {
            "message": format!("provider must be one of: {}", provider_api_keys().join(", ")),
            "type": "invalid_request_error",
        }
    })
}

/// `data.voices || []` / `Object.values(data.byLang || {}).flatMap(l => l.voices || [])`
/// (`route.js:53-55`).
pub fn raw_voices(data: &Value, lang: bool) -> Vec<Value> {
    if lang {
        data.get("voices").and_then(Value::as_array).cloned().unwrap_or_default()
    } else {
        let mut out = Vec::new();
        if let Some(by_lang) = data.get("byLang").and_then(Value::as_object) {
            for entry in by_lang.values() {
                if let Some(voices) = entry.get("voices").and_then(Value::as_array) {
                    out.extend(voices.iter().cloned());
                }
            }
        }
        out
    }
}

fn str_field(v: &Value, key: &str) -> String {
    // JS `v.lang || ""` / `v.gender || ""` (`route.js:62-63`): only
    // truthy strings survive; everything else becomes "".
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or_default().to_string()
}

/// Voice-row mapping (`route.js:59-65`): `{ id, name, lang || "",
/// gender || "", model: `${alias}/${v.id}` }`. `id`/`name` pass through
/// as-is (missing → null).
pub fn shape_voice(v: &Value, alias: &str) -> Value {
    let id = v.get("id").cloned().unwrap_or(Value::Null);
    let id_str = v.get("id").and_then(Value::as_str).unwrap_or_default();
    json!({
        "id": id,
        "name": v.get("name").cloned().unwrap_or(Value::Null),
        "lang": str_field(v, "lang"),
        "gender": str_field(v, "gender"),
        "model": format!("{alias}/{id_str}"),
    })
}

/// `{ object: "list", data }` payload (`route.js:67`).
pub fn list_body(rows: Vec<Value>) -> Value {
    json!({ "object": "list", "data": rows })
}

/// GET handler — stays JS (upstream fetch / listTtsVoices IO + Response).
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler stays JS".to_string())
}

/// OPTIONS handler — stays JS (bare Response with CORS headers).
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}
