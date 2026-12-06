//! Expectations from `route.js:25-47,67-104,123-132`.

use serde_json::json;
use xiaomi_mimo_auto_import::{candidate_paths, invalid_json_body, not_found_body, shape_found_response};

#[test]
fn paths_and_shaping() {
    assert_eq!(
        candidate_paths("/home/u", "linux", None),
        vec!["/home/u/.local/share/mimocode/auth.json".to_string()]
    );
    assert_eq!(candidate_paths("/home/u", "darwin", None).len(), 2);
    assert!(candidate_paths("/home/u", "darwin", None)[1].contains("Library/Application Support/mimocode"));
    assert_eq!(
        candidate_paths("C:\\Users\\u", "win32", Some("D:\\AppData")),
        vec![
            "C:\\Users\\u/.local/share/mimocode/auth.json".to_string(),
            "D:\\AppData/Xiaomi MiMo/auth.json".to_string(),
        ]
    );
    assert!(candidate_paths("C:\\Users\\u", "win32", None)[1].contains("AppData/Roaming/Xiaomi MiMo"));

    let body = not_found_body(&["a.json".into(), "b.json".into()]);
    assert!(body["error"].as_str().unwrap().contains("a.json\nb.json"));

    assert_eq!(shape_found_response(&json!({}), "s", None)["error"], json!("No Xiaomi credentials found in auth.json. Please sign in to Xiaomi MiMo Desktop."));
    assert_eq!(
        shape_found_response(&json!({"xiaomi": {"key": "bad"}}), "s", None)["error"],
        json!("Xiaomi key does not appear to be a valid API key (expected sk- prefix).")
    );
    let out = shape_found_response(
        &json!({"xiaomi": {"key": " sk-1 ", "metadata": {"uid": "u1"}}}),
        "/p/auth.json",
        None,
    );
    assert_eq!(out["found"], json!(true));
    assert_eq!(out["apiKey"], json!("sk-1"));
    assert_eq!(out["uid"], json!("u1"));
    assert_eq!(out["baseUrl"], json!("https://api.xiaomimimo.com/v1"));
    assert_eq!(out["mimoPassToken"], json!(null));
    assert_eq!(invalid_json_body()["error"], json!("auth.json is not valid JSON. Please sign in to Xiaomi MiMo Desktop again."));
}
