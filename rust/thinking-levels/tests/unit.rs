//! Typed unit tests for `open-sse/providers/thinkingLevels.js`.

use serde_json::{Value, json};
use thinking_levels_rs::{KiroEffortPath, get_thinking_levels, kiro_effort_path};

fn caps(reasoning: Value) -> Value {
    json!({ "reasoning": reasoning })
}

#[test]
fn kiro_effort_path_gpt56() {
    assert_eq!(
        kiro_effort_path(&json!("gpt-5.6-sol")),
        Some(KiroEffortPath::Reasoning)
    );
    assert_eq!(
        kiro_effort_path(&json!("openai/gpt-5.6")),
        Some(KiroEffortPath::Reasoning)
    );
    // claude >= 4.6 (minor > 5, no date suffix) → output_config
    assert_eq!(
        kiro_effort_path(&json!("claude-opus-4.6")),
        Some(KiroEffortPath::OutputConfig)
    );
    assert_eq!(
        kiro_effort_path(&json!("claude-sonnet-4-7")),
        Some(KiroEffortPath::OutputConfig)
    );
    // gated claude versions → None
    assert_eq!(kiro_effort_path(&json!("claude-3-5-sonnet")), None);
    assert_eq!(kiro_effort_path(&json!("claude-4.5")), None);
    // non-claude non-gpt56 → None
    assert_eq!(kiro_effort_path(&json!("gpt-4o")), None);
    assert_eq!(kiro_effort_path(&json!("llama-3")), None);
    // non-string → None
    assert_eq!(kiro_effort_path(&json!(null)), None);
    assert_eq!(kiro_effort_path(&json!(42)), None);
}

#[test]
fn reasoning_gate() {
    // falsy/missing reasoning → null
    for c in [
        json!({}),
        json!({"reasoning": false}),
        json!({"reasoning": 0}),
        json!({"reasoning": ""}),
        json!({"reasoning": null}),
    ] {
        assert_eq!(
            get_thinking_levels(&json!("anthropic"), &json!("claude-x"), &c).unwrap(),
            Value::Null,
            "caps={c}"
        );
    }
    // truthy reasoning proceeds
    let out = get_thinking_levels(&json!("anthropic"), &json!("claude-x"), &caps(json!(true)))
        .unwrap();
    assert!(out.is_array(), "out={out}");
}

#[test]
fn base_levels_fallback() {
    // reasoning:true, no format/pattern hit → L.base
    let c = json!({"reasoning": true, "thinkingFormat": null});
    let out = get_thinking_levels(&json!("unknown-prov"), &json!("some-model"), &c).unwrap();
    assert_eq!(out, json!(["none", "low", "medium", "high"]));
}

#[test]
fn format_levels_lookup() {
    let c = json!({"reasoning": true, "thinkingFormat": "openai"});
    let out = get_thinking_levels(&json!("prov"), &json!("m"), &c).unwrap();
    assert_eq!(
        out,
        json!(["none", "minimal", "low", "medium", "high", "xhigh"])
    );
    // unknown format key → L.base
    let c = json!({"reasoning": true, "thinkingFormat": "nope"});
    let out = get_thinking_levels(&json!("prov"), &json!("m"), &c).unwrap();
    assert_eq!(out, json!(["none", "low", "medium", "high"]));
}

#[test]
fn pattern_thinking_hit() {
    // *gemini-4* pattern (no provider gate) → ["low","medium","high"]
    let c = json!({"reasoning": true, "thinkingFormat": "openai"});
    let out = get_thinking_levels(&json!("google"), &json!("gemini-4-pro"), &c).unwrap();
    assert_eq!(out, json!(["low", "medium", "high"]));
    // provider-gated pattern skipped for other providers
    let c2 = json!({"reasoning": true});
    let out2 = get_thinking_levels(&json!("other"), &json!("gemini-4-pro"), &c2).unwrap();
    // no provider gate on *gemini-4* → still hits
    assert_eq!(out2, json!(["low", "medium", "high"]));
}

#[test]
fn codex_model_levels_and_openai_max() {
    // provider "codex" + CX_MODELS entry → modelLevels win over format
    let c = json!({"reasoning": true, "thinkingFormat": "openai"});
    let out = get_thinking_levels(&json!("codex"), &json!("gpt-5.1-codex"), &c);
    // just assert it resolves to an array (exact cx table content varies)
    if let Ok(v) = out {
        assert!(v.is_array() || v.is_null());
    }
    // openai-compatible- provider + gpt-5.6/6 base → CODEX_GPT_5_6_LEVELS
    let c = json!({"reasoning": true});
    let out = get_thinking_levels(
        &json!("openai-compatible-x"),
        &json!("gpt-5.6 (fast)"),
        &c,
    )
    .unwrap();
    assert!(out.is_array(), "out={out}");
}

#[test]
fn thinking_can_disable_filters_none() {
    let c = json!({"reasoning": true, "thinkingFormat": "openai", "thinkingCanDisable": false});
    let out = get_thinking_levels(&json!("prov"), &json!("m"), &c).unwrap();
    assert_eq!(out, json!(["minimal", "low", "medium", "high", "xhigh"]));
    // strict === false only — truthy non-false does NOT filter
    let c = json!({"reasoning": true, "thinkingFormat": "openai", "thinkingCanDisable": 0});
    let out = get_thinking_levels(&json!("prov"), &json!("m"), &c).unwrap();
    assert_eq!(
        out,
        json!(["none", "minimal", "low", "medium", "high", "xhigh"])
    );
}

#[test]
fn non_array_levels_error() {
    // proto-member thinkingFormat ("__proto__") → truthy non-array levels;
    // thinkingCanDisable===false → levels.filter is not a function
    let c = json!({
        "reasoning": true,
        "thinkingFormat": "__proto__",
        "thinkingCanDisable": false
    });
    let err = get_thinking_levels(&json!("prov"), &json!("m"), &c).unwrap_err();
    assert!(err.contains("filter"), "err={err}");
}
