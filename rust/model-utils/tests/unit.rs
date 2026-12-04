//! Typed unit tests for the `open-sse/services/model.js` sync exports.

use modelutils_rs::{
    infer_provider_from_model_name, parse_model, resolve_model_alias_from_map,
    resolve_provider_alias,
};
use serde_json::json;

#[test]
fn resolve_provider_alias_hit_and_miss() {
    // A known alias resolves to its provider id.
    let out = resolve_provider_alias(&json!("gpt")).unwrap();
    assert!(out.is_string());
    // Unknown input echoes verbatim (any JSON type).
    assert_eq!(resolve_provider_alias(&json!("no-such")).unwrap(), json!("no-such"));
    assert_eq!(resolve_provider_alias(&json!(42)).unwrap(), json!(42));
    assert_eq!(resolve_provider_alias(&json!(null)).unwrap(), json!(null));
}

#[test]
fn parse_model_falsy() {
    for v in [json!(null), json!(""), json!(0), json!(false)] {
        let m = parse_model(&v).unwrap();
        assert_eq!(m.to_value(), json!({
            "provider": null, "model": null, "isAlias": false, "providerAlias": null
        }));
    }
}

#[test]
fn parse_model_with_slash() {
    let m = parse_model(&json!("openai/gpt-4o")).unwrap();
    assert_eq!(m.provider, json!("openai"));
    assert_eq!(m.model, json!("gpt-4o"));
    assert!(!m.is_alias);
    assert_eq!(m.provider_alias, json!("openai"));
}

#[test]
fn parse_model_alias_no_slash() {
    let m = parse_model(&json!("my-alias")).unwrap();
    assert_eq!(m.provider, json!(null));
    assert_eq!(m.model, json!("my-alias"));
    assert!(m.is_alias);
    assert_eq!(m.provider_alias, json!(null));
}

#[test]
fn parse_model_array_input() {
    // Array modelStr splits on the "/" element.
    let m = parse_model(&json!(["openai", "/", "gpt-4o"])).unwrap();
    assert_eq!(m.provider, json!("openai"));
    assert_eq!(m.model, json!(["gpt-4o"]));
    assert!(!m.is_alias);
    assert_eq!(m.provider_alias, json!(["openai"]));
    // No slash element → alias.
    let m = parse_model(&json!(["a", "b"])).unwrap();
    assert!(m.is_alias);
    assert_eq!(m.model, json!(["a", "b"]));
}

#[test]
fn parse_model_non_string_truthy_throws() {
    for v in [json!(5), json!(true), json!({"a": 1})] {
        let err = parse_model(&v).unwrap_err();
        assert_eq!(err, "TypeError: modelStr.includes is not a function", "v={v}");
    }
}

#[test]
fn alias_map_string_and_object_forms() {
    // aliases falsy → None.
    assert_eq!(
        resolve_model_alias_from_map(&json!("k"), &json!(null)).unwrap(),
        None
    );
    // String resolved containing "/" → split + provider alias resolve.
    let aliases = json!({"k": "openai/gpt-4o"});
    let out = resolve_model_alias_from_map(&json!("k"), &aliases).unwrap().unwrap();
    assert_eq!(out.provider, json!("openai"));
    assert_eq!(out.model, json!("gpt-4o"));
    // Object resolved with provider+model.
    let aliases = json!({"k": {"provider": "anthropic", "model": "claude-x"}});
    let out = resolve_model_alias_from_map(&json!("k"), &aliases).unwrap().unwrap();
    assert_eq!(out.provider, json!("anthropic"));
    assert_eq!(out.model, json!("claude-x"));
    // Resolved string without slash → None.
    let aliases = json!({"k": "plain-model"});
    assert_eq!(resolve_model_alias_from_map(&json!("k"), &aliases).unwrap(), None);
    // Missing key → None.
    assert_eq!(
        resolve_model_alias_from_map(&json!("zzz"), &json!({"k": "a/b"})).unwrap(),
        None
    );
}

#[test]
fn alias_map_indexed_aliases() {
    // `aliases` as an array: alias "0" indexes element 0.
    let aliases = json!(["openai/gpt-4o", "other"]);
    let out = resolve_model_alias_from_map(&json!("0"), &aliases).unwrap().unwrap();
    assert_eq!(out.provider, json!("openai"));
    // String aliases: "length" member and char indexing.
    let aliases = json!("ab");
    assert_eq!(
        resolve_model_alias_from_map(&json!("length"), &aliases).unwrap(),
        None // resolved = 2 → truthy number, not string/object → None
    );
}

#[test]
fn infer_provider_rules() {
    for (model, want) in [
        ("codex-auto-review", "codex"),
        ("gpt-5.1", "codex"),
        ("gpt-6-sol", "codex"),
        ("gpt-6-chat", "codex"),
        ("gpt-daybreak-blue", "codex"),
        ("gpt-reserve", "codex"),
        ("claude-sonnet-4", "anthropic"),
        ("us.anthropic.claude", "bedrock"),
        ("eu.meta.llama", "bedrock"),
        ("ap.amazon.nova", "bedrock"),
        ("global.xai.grok", "bedrock"),
        ("gemini-2.5-pro", "gemini"),
        ("gpt-4o", "openai"),
        ("o3-mini", "openai"),
        ("o4-mini", "openai"),
        ("o1-preview", "openai"),
        ("deepseek-v3", "openrouter"),
        ("unknown-model", "openai"),
    ] {
        assert_eq!(
            infer_provider_from_model_name(&json!(model)).unwrap(),
            want,
            "model={model}"
        );
    }
    // Falsy → openai; non-string truthy → TypeError.
    assert_eq!(infer_provider_from_model_name(&json!(null)).unwrap(), "openai");
    assert_eq!(infer_provider_from_model_name(&json!(0)).unwrap(), "openai");
    assert!(infer_provider_from_model_name(&json!(7)).is_err());
    // Case-insensitive (JS toLowerCase).
    assert_eq!(
        infer_provider_from_model_name(&json!("GPT-5.1")).unwrap(),
        "codex"
    );
    assert_eq!(
        infer_provider_from_model_name(&json!("Claude-Opus")).unwrap(),
        "anthropic"
    );
}
