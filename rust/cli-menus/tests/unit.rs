use cli_menus::{build_provider_header, count_connections_by_provider, display_api_keys_box, format_combo_label, format_model, get_auth_type, provider_alias, PROVIDER_MODELS};
use serde_json::json;

#[test]
fn auth_and_counts() {
    assert_eq!(get_auth_type("claude"), "oauth");
    assert_eq!(get_auth_type("openai"), "apikey");
    assert_eq!(get_auth_type("nope"), "apikey");
    assert_eq!(provider_alias("claude"), "cc");
    assert_eq!(provider_alias("openai"), "openai");
    assert_eq!(provider_alias("nope"), "nope");
    let c = count_connections_by_provider(&[
        json!({"provider": "claude"}), json!({"providerId": "codex"}),
        json!({"provider": "", "providerId": "codex"}), json!({}),
    ]);
    assert_eq!(c["claude"], 1);
    assert_eq!(c["codex"], 2);
    assert_eq!(c["undefined"], 1);
}

#[test]
fn header_and_tables() {
    assert_eq!(PROVIDER_MODELS.iter().find(|(a, _)| *a == "cc").unwrap().1.len(), 3);
    let h = build_provider_header("claude");
    assert!(h.contains("Alias:"), "{h}");
    assert!(h.contains("cc/claude-opus-4-5-20251101"), "{h}");
    assert!(!h.contains("more)"));
    let h2 = build_provider_header("openai");
    assert!(h2.contains("(+0 more)") == false);
    let h3 = build_provider_header("unknown-x");
    assert!(h3.contains("No models configured"), "{h3}");
}

#[test]
fn model_and_label() {
    assert_eq!(format_model(&json!("m")), "m");
    assert_eq!(format_model(&json!({"id": "x"})), "x");
    assert_eq!(format_model(&json!({"name": "n"})), "n");
    assert_eq!(format_model(&json!({"provider": "p", "model": "mm"})), "p/mm");
    assert_eq!(format_model(&json!(42)), "42");
    assert_eq!(format_combo_label(&json!({"name": "c1", "models": ["a", {"id": "b"}]})), "c1: a \u{2192} b");
    let long = format_combo_label(&json!({"name": "c", "models": ["x".repeat(50)]}));
    assert!(long.ends_with("...") && long.chars().count() <= 44, "{long}");
}

#[test]
fn keys_box() {
    let empty = display_api_keys_box(&[]);
    assert!(empty.iter().any(|l| l.contains("No API keys found")), "{empty:?}");
    let one = display_api_keys_box(&[json!({"name": "main", "masked_key": "sk-****", "created": "2026-01-01", "last_used": null})]);
    assert!(one.iter().any(|l| l.contains("Your API Keys (1):")), "{one:?}");
    assert!(one.iter().any(|l| l.contains("Last used: Never")));
    assert!(one.iter().any(|l| l.contains("Create New API Key")));
}
