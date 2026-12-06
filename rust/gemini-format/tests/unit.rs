//! Typed tests; expectations pinned to `cases.jsonl` rows.

use gemini_format::{clean_json_schema_for_antigravity, convert_open_ai_content_to_parts, extract_text_content, normalize_gemini_contents, sanitize_function_response_payload, try_parse_json};
use serde_json::json;

#[test]
fn string_content_becomes_text_part() {
    // Corpus row: convertOpenAIContentToParts("x") -> [{"text": "x"}]
    assert_eq!(convert_open_ai_content_to_parts(&json!("x")).unwrap(), json!([{"text": "x"}]));
}

#[test]
fn object_extract_and_parse() {
    // Corpus rows: extractTextContent({a:{b:c}}, "abc") -> ""; tryParseJSON(null) -> null
    assert_eq!(extract_text_content(&json!({"a": {"b": "c"}}), Some("abc".into())).unwrap(), json!(""));
    assert_eq!(try_parse_json(&json!(null)).unwrap(), serde_json::Value::Null);
}

#[test]
fn schema_and_payload_passthrough() {
    // Corpus rows: cleanJSONSchemaForAntigravity("x") -> "x"; sanitize(["a",1]) -> ["a",1]
    assert_eq!(clean_json_schema_for_antigravity(&json!("x")).unwrap(), json!("x"));
    assert_eq!(sanitize_function_response_payload(&json!(["a", 1])).unwrap(), json!(["a", 1]));
}

#[test]
fn non_iterable_contents_errors() {
    // Corpus row: normalizeGeminiContents({a:{b:c}}) -> "(contents || []) is not iterable"
    let err = normalize_gemini_contents(&json!({"a": {"b": "c"}}), None).unwrap_err();
    assert!(err.contains("not iterable"), "err={err}");
}
