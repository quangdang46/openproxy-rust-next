//! Pure helpers ported from
//! `src/app/api/media-providers/tts/minimax/voices/route.js`
//! (`normalizeMiniMaxVoices`, `inferLanguage`, query defaults); the DB
//! connection lookup, the MiniMax fetch and `NextResponse` stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `VOICE_GROUPS` (`route.js:9-14`).
pub const VOICE_GROUPS: [(&str, &str); 4] = [
    ("system_voice", "System"),
    ("voice_cloning", "Cloned"),
    ("voice_generation", "Generated"),
    ("music_generation", "Music"),
];

/// `MINIMAX_VOICE_ENDPOINTS` (`route.js:4-7`).
pub fn endpoint_for(provider: &str) -> Option<&'static str> {
    Some(match provider {
        "minimax" => "https://api.minimax.io/v1/get_voice",
        "minimax-cn" => "https://api.minimaxi.com/v1/get_voice",
        _ => return None,
    })
}

/// Query defaults (`route.js:68-69`): `provider` is `"minimax-cn"` only
/// when the param is exactly that, else `"minimax"`; `voice_type` falls
/// back to `"all"` when missing/empty.
pub fn parse_query(request: &Value) -> (String, String) {
    let params = request.get("searchParams");
    let get = |k: &str| params.and_then(|p| p.get(k)).and_then(Value::as_str);
    let provider = if get("provider") == Some("minimax-cn") { "minimax-cn" } else { "minimax" }.to_string();
    let voice_type = get("voice_type").filter(|s| !s.is_empty()).unwrap_or("all").to_string();
    (provider, voice_type)
}

/// `inferLanguage(voiceId)` (`route.js:16-20`): non-string/blank or
/// no-underscore ids are `"Custom"`; otherwise the first `_` segment
/// (or `"Custom"` when empty).
pub fn infer_language(voice_id: Option<&str>) -> String {
    let value = voice_id.map(str::trim).unwrap_or_default();
    if !value.contains('_') {
        return "Custom".to_string();
    }
    let first = value.split('_').next().unwrap_or_default();
    if first.is_empty() { "Custom".to_string() } else { first.to_string() }
}

/// `addVoice` (`route.js:22-26`): creates the language bucket with
/// `name == code` when missing, and skips a voice whose id is present.
pub fn add_voice(by_lang: &mut Map<String, Value>, code: &str, voice: Value) {
    let entry = by_lang
        .entry(code.to_string())
        .or_insert_with(|| json!({ "code": code, "name": code, "voices": [] }));
    let voices = entry.get_mut("voices").and_then(Value::as_array_mut).expect("voices array");
    let id = voice.get("id").cloned().unwrap_or(Value::Null);
    if voices.iter().any(|v| v.get("id") == Some(&id)) {
        return;
    }
    voices.push(voice);
}

fn str_field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// `normalizeMiniMaxVoices(data)` (`route.js:28-59`): walks
/// `VOICE_GROUPS`, skips items without a voice id, labels non-system
/// voices `` `${name} · ${label}` ``, sorts languages with `"Custom"`
/// last and each voice list by name.
pub fn normalize_voices(data: &Value) -> Value {
    let mut by_lang: Map<String, Value> = Map::new();
    for (key, label) in VOICE_GROUPS {
        let items: Vec<Value> = data
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for item in &items {
            let voice_id = match str_field(item, "voice_id").or_else(|| str_field(item, "voiceId")) {
                Some(id) => id.to_string(),
                None => continue,
            };
            let voice_name = str_field(item, "voice_name")
                .or_else(|| str_field(item, "voiceName"))
                .unwrap_or(&voice_id)
                .to_string();
            let is_system = key == "system_voice";
            let lang = if is_system { infer_language(Some(&voice_id)) } else { "Custom".to_string() };
            let name = if is_system { voice_name } else { format!("{voice_name} · {label}") };
            add_voice(&mut by_lang, &lang, json!({
                "id": voice_id,
                "name": name,
                "lang": lang,
                "category": key,
            }));
        }
    }
    let mut languages: Vec<Value> = by_lang.values().cloned().collect();
    languages.sort_by(|a, b| {
        let ac = a.get("code").and_then(Value::as_str).unwrap_or_default();
        let bc = b.get("code").and_then(Value::as_str).unwrap_or_default();
        match (ac == "Custom", bc == "Custom") {
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => {
                let an = a.get("name").and_then(Value::as_str).unwrap_or_default();
                let bn = b.get("name").and_then(Value::as_str).unwrap_or_default();
                an.cmp(bn)
            }
        }
    });
    // `route.js:54-56` sorts each language's voices by name.
    let mut by_lang_sorted: Map<String, Value> = by_lang;
    for lang in &languages {
        if let Some(code) = lang.get("code").and_then(Value::as_str) {
            if let Some(entry) = by_lang_sorted.get_mut(code) {
                if let Some(voices) = entry.get_mut("voices").and_then(Value::as_array_mut) {
                    voices.sort_by(|a, b| {
                        let an = a.get("name").and_then(Value::as_str).unwrap_or_default();
                        let bn = b.get("name").and_then(Value::as_str).unwrap_or_default();
                        an.cmp(bn)
                    });
                }
            }
        }
    }
    json!({ "languages": languages, "byLang": by_lang_sorted })
}

/// Response body (`route.js:105-109`): with a lang filter, `{ voices }`
/// for that language (empty when unknown); else the normalized payload.
pub fn shape_response(normalized: &Value, lang_filter: Option<&str>) -> Value {
    match lang_filter {
        Some(code) if !code.is_empty() => {
            let voices = normalized
                .get("byLang")
                .and_then(|b| b.get(code))
                .and_then(|e| e.get("voices"))
                .cloned()
                .unwrap_or_else(|| json!([]));
            json!({ "voices": voices })
        }
        _ => normalized.clone(),
    }
}

/// GET handler — stays JS (DB + MiniMax fetch + NextResponse).
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler stays JS".to_string())
}
