//! Typed unit tests for `adjust_max_tokens` covering the semantics of
//! `open-sse/translator/formats/maxTokens.js` (see `.maxTokens.orig.js`).

use max_tokens::{
    BUDGET_TOKENS_BUFFER, DEFAULT_MAX_TOKENS, DEFAULT_MIN_TOKENS, MaxTokensInput, adjust_max_tokens,
};
use serde_json::json;

fn input(max_tokens: Option<f64>, has_tools: bool, budget: Option<f64>) -> MaxTokensInput {
    MaxTokensInput {
        max_tokens,
        has_tools,
        thinking_budget_tokens: budget,
    }
}

#[test]
fn defaults_when_max_tokens_absent() {
    assert_eq!(
        adjust_max_tokens(&MaxTokensInput::default(), None),
        DEFAULT_MAX_TOKENS
    );
}

#[test]
fn honours_explicit_max_tokens() {
    assert_eq!(
        adjust_max_tokens(&input(Some(1234.0), false, None), None),
        1234.0
    );
}

#[test]
fn js_falsy_max_tokens_fall_back_to_default() {
    for falsy in [0.0, -0.0, f64::NAN] {
        assert_eq!(
            adjust_max_tokens(&input(Some(falsy), false, None), None),
            DEFAULT_MAX_TOKENS,
            "max_tokens={falsy}"
        );
    }
}

#[test]
fn tools_bump_low_max_tokens_to_min() {
    assert_eq!(
        adjust_max_tokens(&input(Some(100.0), true, None), None),
        DEFAULT_MIN_TOKENS
    );
    // Already above the floor: unchanged.
    assert_eq!(
        adjust_max_tokens(&input(Some(40_000.0), true, None), None),
        40_000.0
    );
    // No tools: no bump.
    assert_eq!(
        adjust_max_tokens(&input(Some(100.0), false, None), None),
        100.0
    );
}

#[test]
fn thinking_budget_forces_strictly_greater() {
    // max_tokens == budget → bump to budget + 1024.
    assert_eq!(
        adjust_max_tokens(&input(Some(16_000.0), false, Some(16_000.0)), None),
        16_000.0 + BUDGET_TOKENS_BUFFER
    );
    // max_tokens below budget → bump.
    assert_eq!(
        adjust_max_tokens(&input(Some(8_000.0), false, Some(16_000.0)), None),
        16_000.0 + BUDGET_TOKENS_BUFFER
    );
    // Already above budget → unchanged.
    assert_eq!(
        adjust_max_tokens(&input(Some(32_000.0), false, Some(16_000.0)), None),
        32_000.0
    );
}

#[test]
fn falsy_budget_is_ignored() {
    for falsy in [0.0, -0.0, f64::NAN] {
        assert_eq!(
            adjust_max_tokens(&input(Some(16_000.0), false, Some(falsy)), None),
            16_000.0,
            "budget={falsy}"
        );
    }
}

#[test]
fn ceiling_clamps_result() {
    assert_eq!(
        adjust_max_tokens(&input(Some(100_000.0), false, None), Some(50_000.0)),
        50_000.0
    );
    // Below ceiling: unchanged.
    assert_eq!(
        adjust_max_tokens(&input(Some(1_000.0), false, None), Some(50_000.0)),
        1_000.0
    );
    // None ceiling → JS default parameter (64000).
    assert_eq!(
        adjust_max_tokens(&input(Some(100_000.0), false, None), None),
        DEFAULT_MAX_TOKENS
    );
}

#[test]
fn tools_then_budget_then_ceiling_order() {
    // tools bump first, then budget check sees the bumped value.
    let out = adjust_max_tokens(&input(Some(100.0), true, Some(40_000.0)), None);
    assert_eq!(out, 40_000.0 + BUDGET_TOKENS_BUFFER);
    // …but the ceiling still wins last.
    let out = adjust_max_tokens(&input(Some(100.0), true, Some(40_000.0)), Some(30_000.0));
    assert_eq!(out, 30_000.0);
}

#[test]
fn from_body_extracts_js_semantics() {
    let body = json!({
        "max_tokens": 100,
        "tools": [{"type": "function"}],
        "thinking": {"budget_tokens": 500}
    });
    let input = MaxTokensInput::from_body(&body);
    assert_eq!(input.max_tokens, Some(100.0));
    assert!(input.has_tools);
    assert_eq!(input.thinking_budget_tokens, Some(500.0));

    // Non-array tools → no bump (mirrors Array.isArray check).
    let body = json!({"tools": {"not": "an array"}});
    assert!(!MaxTokensInput::from_body(&body).has_tools);
    // Empty tools array → no bump.
    let body = json!({"tools": []});
    assert!(!MaxTokensInput::from_body(&body).has_tools);

    // Non-object thinking → no budget (?. semantics).
    let body = json!({"thinking": 42});
    assert_eq!(
        MaxTokensInput::from_body(&body).thinking_budget_tokens,
        None
    );
    let body = json!({"thinking": {"budget_tokens": null}});
    assert_eq!(
        MaxTokensInput::from_body(&body).thinking_budget_tokens,
        None
    );
}

#[test]
fn from_body_non_numeric_fields_become_absent() {
    // Documented numeric-only divergence: JS would echo these back.
    for v in [json!("100"), json!(true), json!({}), json!([])] {
        let body = json!({"max_tokens": v});
        assert_eq!(MaxTokensInput::from_body(&body).max_tokens, None);
    }
}
