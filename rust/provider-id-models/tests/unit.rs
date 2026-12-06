//! Expectations from `route.js:25-97,203,249`.

use provider_id_models::{
    append_codex_review_models, parse_claude_models, parse_codex_models, parse_gemini_cli_models,
    parse_github_models, parse_openai_style_models, pick_list_field, route_nous_models,
};
use serde_json::json;

#[test]
fn parsers() {
    // parseOpenAIStyleModels (:25-28): array passthrough, data/models/results chain
    assert_eq!(parse_openai_style_models(&json!([1, 2])), json!([1, 2]));
    assert_eq!(parse_openai_style_models(&json!({"models": [1]})), json!([1]));
    assert_eq!(parse_openai_style_models(&json!({"results": [2]})), json!([2]));
    assert_eq!(parse_openai_style_models(&json!({})), json!([]));
    // empty array is truthy in JS, so data:[] wins over models (:27)
    assert_eq!(parse_openai_style_models(&json!({"data": [], "models": [1]})), json!([]));
    assert_eq!(pick_list_field(&json!({"data": [1]}), "data"), json!([1]));
    assert_eq!(pick_list_field(&json!({}), "data"), json!([]));

    // parseGeminiCliModels array branch (:33-38)
    let out = parse_gemini_cli_models(&json!({"models": [
        {"id": "a", "displayName": "A"},
        {"model": "b", "name": "B"},
        {"name": "c"},
        {"x": 1},
    ]}));
    assert_eq!(out, vec![json!({"id": "a", "name": "A"}), json!({"id": "b", "name": "B"}), json!({"id": "c", "name": "c"})]);
    // object branch (:41-47): isInternal dropped
    let out = parse_gemini_cli_models(&json!({"models": {
        "m1": {"displayName": "M1"},
        "m2": {"isInternal": true, "displayName": "M2"},
    }}));
    assert_eq!(out, vec![json!({"id": "m1", "name": "M1"})]);
    assert!(parse_gemini_cli_models(&json!({})).is_empty());

    // appendCodexReviewModels (:53-70): chat models gain -review, image/embed do not
    let out = append_codex_review_models(&json!([
        {"id": "gpt-x", "display_name": "GPT X"},
        {"id": "gpt-x-review"},
        {"id": "img-1", "type": "image"},
        {"id": "text-embed-3"},
        {"name": "only-name"},
        {"foo": 1},
    ]));
    assert_eq!(out.len(), 7);
    assert_eq!(out[0]["name"], json!("GPT X"));
    assert_eq!(out[1]["id"], json!("gpt-x-review"));
    assert_eq!(out[1]["name"], json!("GPT X Review"));
    assert_eq!(out[1]["upstreamModelId"], json!("gpt-x"));
    assert_eq!(out[1]["quotaFamily"], json!("review"));
    assert_eq!(out[2]["id"], json!("gpt-x-review")); // already review: no duplicate
    assert_eq!(out[3]["id"], json!("img-1"));
    assert_eq!(out[4]["id"], json!("text-embed-3"));
    assert_eq!(out[5]["id"], json!("only-name"));
    assert_eq!(parse_codex_models(&json!({"data": [{"id": "m"}]})).len(), 2);

    // claude parseResponse (:203)
    let out = parse_claude_models(&json!({"data": [{"id": "c1", "display_name": "C1"}, {"id": "c2"}]}));
    assert_eq!(out, vec![json!({"id": "c1", "name": "C1"}), json!({"id": "c2", "name": "c2"})]);

    // github parseResponse (:249-262)
    let out = parse_github_models(&json!({"data": [
        {"id": "g1", "name": "G1", "version": "1", "capabilities": {"type": "chat"}, "model_picker_enabled": true},
        {"id": "g2", "capabilities": {"type": "embedding"}},
        {"id": "g3", "capabilities": {"type": "chat"}, "policy": {"state": "disabled"}},
    ]}));
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["id"], json!("g1"));
    assert_eq!(out[0]["isDefault"], json!(true));
    assert!(parse_github_models(&json!({})).is_empty());

    // nous routing (:83-90)
    let nous_input = json!([{"id": "a/b", "name": "AB"}]);
    let out = route_nous_models(nous_input.as_array().unwrap());
    assert_eq!(out[0]["id"], json!("nous/a/b"));
    assert_eq!(out[0]["upstreamModelId"], json!("a/b"));
}
