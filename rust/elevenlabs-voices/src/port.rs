//! Pure helper ported from
//! `src/app/api/media-providers/tts/elevenlabs/voices/route.js`
//! (`addToLang` grouping + the primary/verified language loop);
//! the GET handler (network IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `addToLang(code, voice)` (`route.js:28`): groups voices by
/// language code, deduping by `voice_id` within a group. The
/// display name comes from `Intl.DisplayNames` in JS; here it is
/// supplied by `lang_name` (JS falls back to the code itself).
pub fn add_to_lang(by_lang: &mut Map<String, Value>, code: &str, voice: &Value, lang_name: &str) {
    let entry = by_lang
        .entry(code.to_string())
        .or_insert_with(|| json!({"code": code, "name": lang_name, "voices": []}));
    let Some(voices) = entry.get_mut("voices").and_then(Value::as_array_mut) else {
        return;
    };
    let voice_id = voice.get("voice_id");
    if voices.iter().any(|v| v.get("id") == voice_id && voice_id.is_some()) {
        return;
    }
    let gender = voice
        .get("labels")
        .and_then(|l| l.get("gender"))
        .cloned()
        .unwrap_or_else(|| json!(""));
    let free = voice.get("category") == Some(&Value::String("premade".into()))
        || voice.get("is_owner") == Some(&Value::Bool(true));
    voices.push(json!({
        "id": voice.get("voice_id").cloned().unwrap_or(Value::Null),
        "name": voice.get("name").cloned().unwrap_or(Value::Null),
        "gender": gender,
        "lang": code,
        "free_users_allowed": free,
    }));
}

/// The grouping loop (`route.js:48`): primary language
/// (`labels.language || "en"`), then every distinct verified
/// language. `lang_name_of` supplies display names.
pub fn group_voices<F: Fn(&str) -> String>(voices: &[Value], lang_name_of: F) -> Map<String, Value> {
    let mut by_lang = Map::new();
    for v in voices {
        let primary = v
            .get("labels")
            .and_then(|l| l.get("language"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("en")
            .to_string();
        add_to_lang(&mut by_lang, &primary, v, &lang_name_of(&primary));
        if let Some(verified) = v.get("verified_languages").and_then(Value::as_array) {
            for vl in verified {
                if let Some(lang) = vl.get("language").and_then(Value::as_str) {
                    if !lang.is_empty() && lang != primary {
                        add_to_lang(&mut by_lang, lang, v, &lang_name_of(lang));
                    }
                }
            }
        }
    }
    by_lang
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (network IO) stays JS".to_string())
}
