use deepseek_web::{append_search_citations, clean_deep_seek_token, format_stream_content, is_search_model, is_thinking_model};
use serde_json::json;

#[test]
fn model_flags() {
    assert_eq!(is_thinking_model(json!("deepseek-r1")).unwrap(), json!(true));
    assert_eq!(is_thinking_model(json!("gpt-4o")).unwrap(), json!(false));
    assert_eq!(is_search_model(json!("fold-x")).unwrap(), json!(true));
    assert!(is_thinking_model(json!(null)).is_err());
}

#[test]
fn formatting() {
    assert_eq!(clean_deep_seek_token(json!("helloFINISHED")).unwrap(), json!("hello"));
    assert_eq!(format_stream_content(json!("a[citation:2]"), json!("search-x")).unwrap(), json!("a[2]"));
    assert_eq!(append_search_citations(json!([{"cite_index": 1, "title": "T", "url": "http://u"}]), json!("search")).unwrap(), json!("[1]: [T](http://u)"));
}
