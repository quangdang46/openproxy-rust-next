use gitbook_content::{resolve_lang, slug_of, slug_path, slugs_from, DEFAULT_LANG};
use serde_json::json;

#[test]
fn lang_and_slugs() {
    assert_eq!(DEFAULT_LANG, "en");
    assert_eq!(resolve_lang(&json!("vi"), true), "vi");
    assert_eq!(resolve_lang(&json!("vi"), false), "en");
    assert_eq!(resolve_lang(&json!(null), true), "en");
}

#[test]
fn slug_shaping() {
    assert_eq!(slug_of("index.md"), None);
    assert_eq!(slug_of("guide/start.md"), Some(vec!["guide".to_string(), "start".to_string()]));
    assert_eq!(slug_of("notes.txt"), None);
    let paths: Vec<String> = ["index.md", "a/b.md", "c.txt", "d.md"].iter().map(|s| s.to_string()).collect();
    assert_eq!(slugs_from(&paths), vec![json!(["a", "b"]), json!(["d"])]);
    assert_eq!(slug_path(&json!(["x", "y"])), "x/y");
    assert_eq!(slug_path(&json!("x/y")), "x/y");
}
