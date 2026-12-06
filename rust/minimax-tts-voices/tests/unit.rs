//! Expectations from
//! `src/app/api/media-providers/tts/minimax/voices/route.js`.

use minimax_tts_voices::{endpoint_for, infer_language, normalize_voices, parse_query, shape_response};
use serde_json::json;

#[test]
fn query_defaults() {
    // route.js:68-69
    assert_eq!(parse_query(&json!({})), ("minimax".to_string(), "all".to_string()));
    assert_eq!(parse_query(&json!({"searchParams": {"provider": "minimax-cn", "voice_type": "cloning"}})), ("minimax-cn".to_string(), "cloning".to_string()));
    assert_eq!(endpoint_for("minimax-cn"), Some("https://api.minimaxi.com/v1/get_voice"));
    assert_eq!(endpoint_for("nope"), None);
}

#[test]
fn infer_language_rules() {
    // route.js:16-20
    assert_eq!(infer_language(Some("English_Female")), "English");
    assert_eq!(infer_language(Some("plain")), "Custom");
    assert_eq!(infer_language(Some("_x")), "Custom");
    assert_eq!(infer_language(None), "Custom");
}

#[test]
fn normalize_groups_and_sorts() {
    // route.js:28-59
    let data = json!({
        "system_voice": [
            {"voice_id": "English_Warm", "voice_name": "Warm"},
            {"voice_id": "Chinese_Calm", "voice_name": "Calm"},
            {"voiceName": "NoId"}
        ],
        "voice_cloning": [{"voiceId": "clone1", "voiceName": "MyClone"}]
    });
    let out = normalize_voices(&data);
    let langs = out["languages"].as_array().unwrap();
    // "Custom" sorts last (route.js:48-52); the rest sort by name (== code here).
    assert_eq!(langs[langs.len() - 1]["code"], json!("Custom"));
    let en = &out["byLang"]["English"];
    assert_eq!(en["name"], json!("English"));
    assert_eq!(en["voices"][0]["name"], json!("Warm"));
    assert_eq!(en["voices"][0]["category"], json!("system_voice"));
    let custom = &out["byLang"]["Custom"];
    assert_eq!(custom["voices"][0]["name"], json!("MyClone · Cloned")); // route.js:41
    assert_eq!(custom["voices"][0]["category"], json!("voice_cloning"));
    // Lang filter (route.js:105-107).
    assert_eq!(shape_response(&out, Some("English"))["voices"].as_array().unwrap().len(), 1);
    assert_eq!(shape_response(&out, Some("missing"))["voices"], json!([]));
}
