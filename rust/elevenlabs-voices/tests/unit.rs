//! Expectations from `route.js:28-58`.

use elevenlabs_voices::group_voices;
use serde_json::json;

#[test]
fn grouping_and_dedupe() {
    let voices = vec![
        json!({"voice_id": "v1", "name": "Alice", "category": "premade", "labels": {"language": "en", "gender": "female"}, "verified_languages": [{"language": "en"}, {"language": "de"}]}),
        json!({"voice_id": "v1", "name": "Alice", "labels": {"language": "en"}}),
        json!({"voice_id": "v2", "name": "Bob", "is_owner": true}),
    ];
    let grouped = group_voices(&voices, |c| c.to_uppercase());
    let en = grouped.get("en").unwrap();
    assert_eq!(en["name"], json!("EN"));
    assert_eq!(en["voices"].as_array().unwrap().len(), 2);
    assert_eq!(en["voices"][0]["free_users_allowed"], json!(true));
    assert_eq!(en["voices"][0]["gender"], json!("female"));
    assert_eq!(en["voices"][1]["free_users_allowed"], json!(true));
    let de = grouped.get("de").unwrap();
    assert_eq!(de["voices"].as_array().unwrap().len(), 1);
    assert_eq!(de["voices"][0]["lang"], json!("de"));
}
