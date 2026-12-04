//! Typed unit tests for `open-sse/providers/models/`.

use models_rs::{
    derive_model_name, is_deep_seek_model, is_muse_spark_model,
    is_opencode_free_tier_model, model_kind, model_quota_family, model_strip,
    model_supported_formats, model_target_format, normalize_model, normalize_model_id,
    opencode_family_formats, with_codex_review_models,
};
use serde_json::json;

#[test]
fn id_predicates() {
    assert!(is_muse_spark_model(&json!("muse-spark-1")));
    assert!(is_muse_spark_model(&json!("openai/muse_spark")));
    assert!(!is_muse_spark_model(&json!("gpt-4")));
    assert!(!is_muse_spark_model(&json!(123)));
    assert!(!is_muse_spark_model(&json!("")));

    assert!(is_deep_seek_model(&json!("deepseek-v3")));
    assert!(is_deep_seek_model(&json!("vendor/DeepSeek-R1")));
    assert!(!is_deep_seek_model(&json!("gpt-4")));

    assert!(is_opencode_free_tier_model(&json!("grok-4-free")));
    assert!(!is_opencode_free_tier_model(&json!("grok-4")));
    // trailing "(…)" group stripped before matching
    assert!(is_opencode_free_tier_model(&json!("grok-4-free (fast)")));
}

#[test]
fn opencode_family() {
    let f = opencode_family_formats(&json!("grok-code-fast-1")).unwrap();
    assert_eq!(f.supported_formats, vec!["openai-responses"]);
    assert_eq!(f.target_format, Some("openai-responses"));

    let f = opencode_family_formats(&json!("deepseek-v4-pro")).unwrap();
    assert_eq!(
        f.supported_formats,
        vec!["openai", "claude", "openai-responses"]
    );
    assert_eq!(f.target_format, None);

    let f = opencode_family_formats(&json!("qwen3-coder")).unwrap();
    assert_eq!(f.supported_formats, vec!["openai", "claude"]);

    assert!(opencode_family_formats(&json!("unknown-model")).is_none());
    assert!(opencode_family_formats(&json!(null)).is_none());
    assert!(opencode_family_formats(&json!("")).is_none());
}

#[test]
fn derive_names() {
    assert_eq!(derive_model_name(&json!("kimi-k2-thinking")), json!("Kimi K2 Thinking"));
    assert_eq!(derive_model_name(&json!("glm-4.6v")), json!("GLM 4.6V (Vision)"));
    assert_eq!(derive_model_name(&json!("minimax-m2")), json!("MiniMax M2"));
    assert_eq!(derive_model_name(&json!("gpt-4o-mini")), json!("GPT 4o Mini"));
    assert_eq!(derive_model_name(&json!("some-random")), json!("some-random"));
    // non-string echo
    assert_eq!(derive_model_name(&json!(42)), json!(42));
    assert_eq!(derive_model_name(&json!(null)), json!(null));
}

#[test]
fn normalize() {
    assert_eq!(normalize_model_id(&json!("gpt-4-1")), json!("gpt-4.1"));
    assert_eq!(normalize_model_id(&json!(5)), json!(5));

    // string wraps as {id}
    let m = normalize_model(&json!("gpt-4o")).unwrap();
    assert_eq!(m["id"], json!("gpt-4o"));
    assert_eq!(m["name"], json!("GPT 4o"));

    // existing name wins
    let m = normalize_model(&json!({"id": "x", "name": "Custom"})).unwrap();
    assert_eq!(m["name"], json!("Custom"));

    // null throws
    assert!(normalize_model(&json!(null)).is_err());
    // derived name appended after spread keys
    let m = normalize_model(&json!({"id": "kimi-k2", "kind": "llm"})).unwrap();
    assert_eq!(m["name"], json!("Kimi K2"));
    assert_eq!(m["kind"], json!("llm"));
}

#[test]
fn schema_accessors() {
    assert_eq!(model_kind(&json!(null)), json!("llm"));
    assert_eq!(model_kind(&json!({"type": "embedding"})), json!("embedding"));
    assert_eq!(model_kind(&json!({"kind": "", "type": "vision"})), json!("vision"));
    assert_eq!(model_kind(&json!({})), json!("llm"));

    assert_eq!(model_quota_family(&json!(null)), json!("normal"));
    assert_eq!(
        model_quota_family(&json!({"quotaFamily": "review"})),
        json!("review")
    );

    assert_eq!(model_strip(&json!(null)), json!([]));
    assert_eq!(model_strip(&json!({"strip": ["a"]})), json!(["a"]));
    assert_eq!(model_strip(&json!({"strip": ""})), json!([]));

    assert_eq!(model_target_format(&json!(null)), json!(null));
    assert_eq!(
        model_target_format(&json!({"targetFormat": "claude"})),
        json!("claude")
    );
    assert_eq!(model_target_format(&json!({"targetFormat": 0})), json!(null));

    assert_eq!(model_supported_formats(&json!(null)), json!(null));
    assert_eq!(
        model_supported_formats(&json!({"supportedFormats": ["openai"]})),
        json!(["openai"])
    );
}

#[test]
fn codex_review_models() {
    let models = json!([
        {"id": "gpt-5", "name": "GPT-5", "kind": "llm"},
        {"id": "gpt-5-review", "kind": "llm"},
        {"id": "embed", "kind": "embedding"},
        {"id": "x", "type": "llm", "upstreamModelId": "up-x"},
    ]);
    let out = with_codex_review_models(&models).unwrap();
    let arr = out.as_array().unwrap();
    // gpt-5 → original + review variant; gpt-5-review unchanged;
    // embed unchanged (non-llm); x → original + variant.
    assert_eq!(arr.len(), 6);
    assert_eq!(arr[1]["id"], json!("gpt-5-review"));
    assert_eq!(arr[1]["name"], json!("GPT-5 Review"));
    assert_eq!(arr[1]["quotaFamily"], json!("review"));
    assert_eq!(arr[1]["upstreamModelId"], json!("gpt-5"));
    assert_eq!(arr[2]["id"], json!("gpt-5-review")); // already-suffixed kept as-is
    assert_eq!(arr[3]["kind"], json!("embedding"));
    assert_eq!(arr[5]["upstreamModelId"], json!("up-x")); // truthy upstream kept
    assert_eq!(arr[5]["id"], json!("x-review"));

    // non-array → error; null item → error
    assert!(with_codex_review_models(&json!("x")).is_err());
    assert!(with_codex_review_models(&json!([null])).is_err());
    // llm model without id → error
    assert!(with_codex_review_models(&json!([{"kind": "llm"}])).is_err());
    // non-string id → error
    assert!(with_codex_review_models(&json!([{"id": 5}])).is_err());
}
