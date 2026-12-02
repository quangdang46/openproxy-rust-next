use deepseek_stream_format_rs::{
    append_search_citations, clean_deep_seek_token, format_stream_content, is_search_model,
    is_thinking_model,
};
use serde_json::{Value, json};

#[test]
fn model_checks() {
    assert!(is_thinking_model("deepseek-reasoner"));
    assert!(is_thinking_model("R1-FAST"));
    assert!(!is_thinking_model("deepseek-chat"));
    assert!(is_search_model("web-search"));
    assert!(is_search_model("fold"));
    assert!(!is_search_model("deepseek-chat"));
}

#[test]
fn clean_token_strips_finished_then_prefix() {
    assert_eq!(clean_deep_seek_token("FINISHEDhello"), "hello");
    assert_eq!(clean_deep_seek_token("aFINISHEDb"), "ab");
    assert_eq!(clean_deep_seek_token("SEARCH results"), "results");
    assert_eq!(clean_deep_seek_token("WEB_SEARCH\tx"), "x");
    // Ordered alternation: SEARCH wins over SEARCHING.
    assert_eq!(clean_deep_seek_token("searching x"), "ing x");
    assert_eq!(clean_deep_seek_token("plain text"), "plain text");
    // JS \s includes U+00A0.
    assert_eq!(clean_deep_seek_token("search\u{a0}x"), "x");
}

#[test]
fn format_content_citations() {
    assert_eq!(format_stream_content("a [citation:12] b", "deepseek-chat"), "a [citation:12] b");
    assert_eq!(format_stream_content("a [citation:12] b", "search"), "a [12] b");
    assert_eq!(format_stream_content("a [citation:12] b", "search-silent"), "a  b");
    assert_eq!(format_stream_content("SEARCH [citation:3]x", "fold"), "[3]x");
    // Non-matching citation stays literal.
    assert_eq!(format_stream_content("[citation:x] [citation:]", "search"), "[citation:x] [citation:]");
}

#[test]
fn append_citations_filters_sorts_and_formats() {
    let results = vec![
        json!({"cite_index": 2, "title": "T2", "url": "u2"}),
        json!({"cite_index": 0, "title": "dropped", "url": "u0"}),
        json!({"cite_index": "10", "title": "T10", "url": "u10"}),
        json!({"title": "no ci", "url": "u3"}),
        json!({"cite_index": 1, "title": "T1"}),
    ];
    let out = append_search_citations(&results, "search").unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3);
    // Numeric coercion: "10" sorts after 2; missing url → "undefined".
    assert_eq!(lines[0], "[1]: [T1](undefined)");
    assert_eq!(lines[1], "[2]: [T2](u2)");
    assert_eq!(lines[2], "[10]: [T10](u10)");
}

#[test]
fn append_citations_short_circuits_and_errors() {
    assert_eq!(append_search_citations(&[], "search").unwrap(), "");
    let r = vec![json!({"cite_index": 1})];
    assert_eq!(append_search_citations(&r, "search-silent").unwrap(), "");
    // nullish element → JS TypeError message.
    let bad = vec![Value::Null];
    assert_eq!(
        append_search_citations(&bad, "search").unwrap_err(),
        "Cannot read properties of null (reading 'cite_index')"
    );
    let undef = vec![json!({"$undefined": true})];
    assert_eq!(
        append_search_citations(&undef, "search").unwrap_err(),
        "Cannot read properties of undefined (reading 'cite_index')"
    );
}

