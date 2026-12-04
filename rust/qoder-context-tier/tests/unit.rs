//! Typed unit tests for `open-sse/shared/qoder/contextTier.js`.

use contexttier_rs::{
    TierOptions, estimate_qoder_prompt_tokens, get_qoder_context_tiers,
    parse_tier_token_count, resolve_qoder_context_tier,
};
use serde_json::{Value, json};

fn cfg(entries: Value) -> Value {
    json!({"context_config": entries})
}

#[test]
fn parse_tier_token_count_values() {
    assert_eq!(parse_tier_token_count(&json!(850000)), 850000.0);
    assert_eq!(parse_tier_token_count(&json!(123.9)), 123.0); // floor
    assert_eq!(parse_tier_token_count(&json!(0)), 0.0);
    assert_eq!(parse_tier_token_count(&json!(-5)), 0.0);
    assert_eq!(parse_tier_token_count(&json!("128k")), 128_000.0);
    assert_eq!(parse_tier_token_count(&json!(" 2 M ")), 2_000_000.0);
    assert_eq!(parse_tier_token_count(&json!("1.5k")), 1_500.0);
    assert_eq!(parse_tier_token_count(&json!("abc")), 0.0);
    assert_eq!(parse_tier_token_count(&json!("10x")), 0.0);
    assert_eq!(parse_tier_token_count(&json!(null)), 0.0);
    assert_eq!(parse_tier_token_count(&json!(true)), 0.0);
    assert_eq!(parse_tier_token_count(&json!([])), 0.0);
}

#[test]
fn tiers_from_config() {
    let model = cfg(json!([
        {"tokenCount": "128k", "name": "Small"},
        {"tokenCount": 256000, "label": "Medium", "isDefault": true},
        {"tokenCount": "1M"},                       // name → "1M"
        {"tokenCount": "bad"},                      // → 0 → skipped
        "junk",                                     // non-object → skipped
        null,
        {"tokenCount": 256000, "name": "Renamed"},  // dup count: name overwritten, isDefault OR'd
    ]));
    let tiers = get_qoder_context_tiers(&model);
    assert_eq!(tiers.len(), 3);
    assert_eq!(tiers[0].name, "Small");
    assert_eq!(tiers[0].token_count, 128_000);
    assert!(!tiers[0].is_default);
    assert_eq!(tiers[1].name, "Renamed"); // later entry wins name
    assert!(tiers[1].is_default);          // isDefault OR'd
    assert_eq!(tiers[2].name, "1M");
    assert_eq!(tiers[2].token_count, 1_000_000);

    // contextConfig camelCase alias + non-array → empty.
    let model = json!({"contextConfig": [{"token_count": 500}]});
    let tiers = get_qoder_context_tiers(&model);
    assert_eq!(tiers.len(), 1);
    assert_eq!(tiers[0].token_count, 500);
    assert_eq!(tiers[0].name, "500"); // no name → numeric
    assert!(get_qoder_context_tiers(&json!({"context_config": "x"})).is_empty());
    assert!(get_qoder_context_tiers(&json!(null)).is_empty());
    assert!(get_qoder_context_tiers(&json!(5)).is_empty());
}

#[test]
fn tier_name_fallbacks() {
    let model = cfg(json!([
        {"tokenCount": 1000, "display_name": "Display"},
        {"tokenCount": 2000, "id": "id-name"},
        {"tokenCount": 3000, "name": "   "},        // blank → numeric
        {"tokenCount": 4000, "name": 42},           // non-string → numeric
    ]));
    let tiers = get_qoder_context_tiers(&model);
    assert_eq!(tiers[0].name, "Display");
    assert_eq!(tiers[1].name, "id-name");
    assert_eq!(tiers[2].name, "3K"); // 3000 → "3K"
    assert_eq!(tiers[3].name, "4K");
}

#[test]
fn estimate_tokens() {
    // null → JS destructuring TypeError.
    let err = estimate_qoder_prompt_tokens(&Value::Null).unwrap_err();
    assert_eq!(
        err,
        "Cannot destructure property 'system' of 'null' as it is null."
    );
    // Empty prompt → JSON {"system":"","messages":[],"tools":[]}.
    let est = estimate_qoder_prompt_tokens(&json!({})).unwrap();
    let text = r#"{"system":"","messages":[],"tools":[]}"#;
    let expect = (text.encode_utf16().count() as f64 / 4.0).ceil();
    assert_eq!(est, expect);
    // Primitives destructure to defaults.
    assert_eq!(
        estimate_qoder_prompt_tokens(&json!(5)).unwrap(),
        estimate_qoder_prompt_tokens(&json!({})).unwrap()
    );
    // CJK units count as 1 each; others /4.
    let p = json!({"system": "", "messages": [{"role":"user","content":"abcd"}]});
    let est = estimate_qoder_prompt_tokens(&p).unwrap();
    let raw = serde_json::to_string(&json!({
        "system": "",
        "messages": [{"role":"user","content":"abcd"}],
        "tools": []
    }))
    .unwrap();
    let units: Vec<u16> = raw.encode_utf16().collect();
    let cjk = units.iter().filter(|&&u| matches!(u, 0x2e80..=0x9fff)).count();
    assert_eq!(est, (cjk as f64 + (units.len() - cjk) as f64 / 4.0).ceil());
}

#[test]
fn resolve_forced_modes() {
    let model = cfg(json!([
        {"tokenCount": 128000, "name": "Small", "isDefault": true},
        {"tokenCount": 256000, "name": "Medium"},
        {"tokenCount": 1000000, "name": "Large"},
    ]));
    let prompt = json!({"system": "hi"});
    // No tiers match → wait, tiers exist.
    // forced:max → largest.
    let r = resolve_qoder_context_tier(
        &model,
        &prompt,
        Some(&TierOptions {
            preference: Some(&json!("max")),
            headroom: None,
        }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.tier.name, "Large");
    assert_eq!(r.reason, "forced:max");
    // forced:default → the isDefault tier.
    let r = resolve_qoder_context_tier(
        &model,
        &prompt,
        Some(&TierOptions {
            preference: Some(&json!(" default ")),
            headroom: None,
        }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.tier.name, "Small");
    assert_eq!(r.reason, "forced:default");
    // Named tier (case/whitespace-insensitive).
    let r = resolve_qoder_context_tier(
        &model,
        &prompt,
        Some(&TierOptions {
            preference: Some(&json!(" medium ")),
            headroom: None,
        }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.tier.name, "Medium");
    assert_eq!(r.reason, "forced:Medium");
    // Named by token count.
    let r = resolve_qoder_context_tier(
        &model,
        &prompt,
        Some(&TierOptions {
            preference: Some(&json!("256k")),
            headroom: None,
        }),
    )
    .unwrap()
    .unwrap();
    assert_eq!(r.tier.name, "Medium");
}

#[test]
fn resolve_auto_path() {
    let model = json!({
        "context_config": [
            {"tokenCount": 128000, "name": "Small", "isDefault": true},
            {"tokenCount": 256000, "name": "Medium"},
            {"tokenCount": 1000000, "name": "Large"},
        ],
        "max_input_tokens": 128000,
    });
    // Huge prompt → need > current → auto:fits picks Medium or Large.
    let big = json!({"system": "x".repeat(2_000_000)});
    let r = resolve_qoder_context_tier(&model, &big, None).unwrap().unwrap();
    assert!(r.reason == "auto:fits" || r.reason == "auto:largest");
    assert!(r.tier.token_count > 128000);
    // Small prompt → need <= current → None.
    let r = resolve_qoder_context_tier(&model, &json!({"system": "hi"}), None)
        .unwrap();
    assert!(r.is_none());
    // No max_input_tokens → current_limit = default tier count.
    let model2 = json!({"context_config": [
        {"tokenCount": 1000, "isDefault": true},
        {"tokenCount": 2000},
    ]});
    // need lands between the two tiers → auto:fits picks 2000.
    let mid = json!({"system": "y".repeat(4_000)});
    let r = resolve_qoder_context_tier(&model2, &mid, None).unwrap().unwrap();
    assert_eq!(r.reason, "auto:fits");
    assert_eq!(r.tier.token_count, 2000);
    // need above every tier → auto:largest.
    let big2 = json!({"system": "y".repeat(200_000)});
    let r = resolve_qoder_context_tier(&model2, &big2, None).unwrap().unwrap();
    assert_eq!(r.reason, "auto:largest");
    assert_eq!(r.tier.token_count, 2000);
}

#[test]
fn resolve_edge_cases() {
    // Empty tiers → None even with options.
    assert!(
        resolve_qoder_context_tier(&json!({}), &json!({}), None)
            .unwrap()
            .is_none()
    );
    // preference non-string coerces via String() → mode "123" matches
    // nothing → auto path → small prompt needs no upgrade → None.
    let model = cfg(json!([{"tokenCount": 1000, "name": "A"}]));
    let r = resolve_qoder_context_tier(
        &model,
        &json!({}),
        Some(&TierOptions {
            preference: Some(&json!(123)),
            headroom: Some(0.5),
        }),
    )
    .unwrap();
    assert!(r.is_none());
    // null prompt → error propagates.
    let model = cfg(json!([{"tokenCount": 1000}]));
    assert!(resolve_qoder_context_tier(&model, &Value::Null, None).is_err());
    // headroom affects need.
    let model = json!({
        "context_config": [
            {"tokenCount": 1000, "isDefault": true},
            {"tokenCount": 2000},
        ],
        "max_input_tokens": 1000,
    });
    // est small; with huge headroom need may exceed → resolution.
    let r = resolve_qoder_context_tier(
        &model,
        &json!({"system": "hello world"}),
        Some(&TierOptions {
            preference: None,
            headroom: Some(1000.0),
        }),
    )
    .unwrap();
    assert!(r.is_some());
}
