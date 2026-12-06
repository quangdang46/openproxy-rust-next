//! Pure helper ported from
//! `src/app/api/media-providers/tts/deepgram/voices/route.js` (model
//! grouping by language); the DB connection lookup, the Deepgram
//! fetch and `Intl.DisplayNames` stay JS — `lang_names` is passed in.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `data.tts || []` (`route.js:28`).
pub fn tts_models(data: &Value) -> Vec<Value> {
    data.get("tts").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// Languages of one model (`route.js:33-35`): `m.languages` when a
/// non-empty array, else the last `-`-separated segment of
/// `canonical_name`, else `"en"`.
pub fn model_languages(m: &Value) -> Vec<String> {
    if let Some(langs) = m.get("languages").and_then(Value::as_array) {
        if !langs.is_empty() {
            return langs.iter().filter_map(Value::as_str).map(str::to_string).collect();
        }
    }
    let last = m
        .get("canonical_name")
        .and_then(Value::as_str)
        .and_then(|n| n.rsplit('-').next())
        .filter(|s| !s.is_empty());
    vec![last.unwrap_or("en").to_string()]
}

/// Gender tag (`route.js:49`): the first of `"masculine"`/`"feminine"`
/// in `metadata.tags`, else `""`.
pub fn gender_of(m: &Value) -> String {
    if let Some(tags) = m.get("metadata").and_then(|md| md.get("tags")).and_then(Value::as_array) {
        for t in tags {
            if let Some(s) = t.as_str() {
                if s == "masculine" || s == "feminine" {
                    return s.to_string();
                }
            }
        }
    }
    String::new()
}

/// Groups TTS models by language (`route.js:30-54`), deduping by voice
/// id within each language, and returns `{ languages, byLang }` with
/// `languages` sorted by display name (`route.js:56`). `lang_names`
/// maps a language code to its display name (JS `Intl.DisplayNames`,
/// `route.js:4,40`); codes absent from the map keep the code itself.
pub fn group_voices(models: &[Value], lang_names: &Map<String, Value>) -> (Vec<Value>, Map<String, Value>) {
    let name_for = |code: &str| -> String {
        lang_names.get(code).and_then(Value::as_str).unwrap_or(code).to_string()
    };
    let mut by_lang: Map<String, Value> = Map::new();
    for m in models {
        let voice_id = m
            .get("canonical_name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .or_else(|| m.get("name").and_then(Value::as_str))
            .unwrap_or_default()
            .to_string();
        let voice_name = m
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(&voice_id)
            .to_string();
        for code in model_languages(m) {
            let entry = by_lang.entry(code.clone()).or_insert_with(|| {
                json!({ "code": code, "name": name_for(&code), "voices": [] })
            });
            let voices = entry.get_mut("voices").and_then(Value::as_array_mut).expect("voices array");
            if !voices.iter().any(|x| x.get("id").and_then(Value::as_str) == Some(voice_id.as_str())) {
                voices.push(json!({
                    "id": voice_id,
                    "name": voice_name,
                    "gender": gender_of(m),
                    "lang": code,
                }));
            }
        }
    }
    let mut languages: Vec<Value> = by_lang.values().cloned().collect();
    languages.sort_by(|a, b| {
        let an = a.get("name").and_then(Value::as_str).unwrap_or_default();
        let bn = b.get("name").and_then(Value::as_str).unwrap_or_default();
        an.cmp(bn)
    });
    (languages, by_lang)
}

/// Response body (`route.js:58-61`): with a lang filter, `{ voices }`
/// for that language (empty when unknown); else `{ languages, byLang }`.
pub fn shape_response(languages: Vec<Value>, by_lang: Map<String, Value>, lang_filter: Option<&str>) -> Value {
    match lang_filter {
        Some(code) if !code.is_empty() => {
            let voices = by_lang
                .get(code)
                .and_then(|e| e.get("voices"))
                .cloned()
                .unwrap_or_else(|| json!([]));
            json!({ "voices": voices })
        }
        _ => json!({ "languages": languages, "byLang": by_lang }),
    }
}

/// GET handler — stays JS (DB + network + Intl.DisplayNames).
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler stays JS".to_string())
}
