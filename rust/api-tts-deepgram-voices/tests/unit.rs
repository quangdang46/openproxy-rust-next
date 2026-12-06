//! Expectations from
//! `src/app/api/media-providers/tts/deepgram/voices/route.js`.

use api_tts_deepgram_voices::{gender_of, group_voices, model_languages, shape_response, tts_models};
use serde_json::{json, Map};

#[test]
fn languages_and_gender() {
    // route.js:33-49
    let m = json!({"canonical_name": "aura-2-thalia-en", "name": "Thalia", "languages": ["en"], "metadata": {"tags": ["masculine"]}});
    assert_eq!(model_languages(&m), vec!["en".to_string()]);
    assert_eq!(gender_of(&m), "masculine");
    // No languages array: last canonical_name segment (route.js:35).
    let fallback = json!({"canonical_name": "aura-2-andromeda-es"});
    assert_eq!(model_languages(&fallback), vec!["es".to_string()]);
    let bare = json!({});
    assert_eq!(model_languages(&bare), vec!["en".to_string()]);
    assert_eq!(tts_models(&json!({"tts": [1]})).len(), 1);
    assert_eq!(tts_models(&json!({})).len(), 0);
}

#[test]
fn grouping_dedupes_and_sorts() {
    // route.js:38-56
    let models = vec![
        json!({"canonical_name": "aura-2-thalia-en", "name": "Thalia", "languages": ["en"], "metadata": {"tags": ["feminine"]}}),
        json!({"canonical_name": "aura-2-thalia-en", "name": "Thalia", "languages": ["en"]}),
        json!({"canonical_name": "aura-2-aster-fr", "name": "Aster", "languages": ["fr"]}),
    ];
    let mut names = Map::new();
    names.insert("en".into(), json!("English"));
    names.insert("fr".into(), json!("French"));
    let (languages, by_lang) = group_voices(&models, &names);
    assert_eq!(languages.len(), 2);
    assert_eq!(languages[0]["name"], json!("English")); // sorted by name (route.js:56)
    assert_eq!(by_lang["en"]["voices"].as_array().unwrap().len(), 1); // deduped (route.js:45)
    assert_eq!(by_lang["en"]["voices"][0]["gender"], json!("feminine"));
    // lang filter shape (route.js:58-61)
    let filtered = shape_response(languages.clone(), by_lang.clone(), Some("en"));
    assert_eq!(filtered["voices"].as_array().unwrap().len(), 1);
    let all = shape_response(languages, by_lang, None);
    assert!(all.get("languages").is_some());
}
