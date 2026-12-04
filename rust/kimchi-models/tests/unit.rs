//! Typed unit tests for `open-sse/services/kimchiModels.js`.

use kimchimodels_rs::{build_kimchi_models_url, normalize_kimchi_model};
use serde_json::{Value, json};

#[test]
fn models_url() {
    assert_eq!(
        build_kimchi_models_url(None),
        "https://llm.kimchi.dev/v1/models/metadata?include_in_cli=true"
    );
    assert_eq!(
        build_kimchi_models_url(Some("")),
        "https://llm.kimchi.dev/v1/models/metadata?include_in_cli=true"
    );
    assert_eq!(
        build_kimchi_models_url(Some("   ")),
        "https://llm.kimchi.dev/v1/models/metadata?include_in_cli=true"
    );
    assert_eq!(
        build_kimchi_models_url(Some("https://x.dev/")),
        "https://x.dev/v1/models/metadata?include_in_cli=true"
    );
    assert_eq!(
        build_kimchi_models_url(Some("https://x.dev///")),
        "https://x.dev/v1/models/metadata?include_in_cli=true"
    );
    assert_eq!(
        build_kimchi_models_url(Some("  https://x.dev/api  ")),
        "https://x.dev/api/v1/models/metadata?include_in_cli=true"
    );
}

#[test]
fn normalize_basic_and_nulls() {
    // Non-objects → None.
    for v in [
        json!(null), json!("x"), json!(42), json!(true), json!([]),
    ] {
        assert!(normalize_kimchi_model(&v).is_none(), "v={v}");
    }
    // No usable id chain → None.
    assert!(normalize_kimchi_model(&json!({"foo": 1})).is_none());
    assert!(normalize_kimchi_model(&json!({"id": "   "})).is_none());
    assert!(normalize_kimchi_model(&json!({"id": 7})).is_none()); // non-string id
    assert!(normalize_kimchi_model(&json!({"id": ""})).is_none());

    let m = normalize_kimchi_model(&json!({
        "slug": "  claude-x  ",
        "provider": "anthropic",
        "reasoning": true,
        "input_modalities": ["text", "image", "audio", 5],
        "limits": {"context_window": 200000, "max_output_tokens": 8192},
        "contextLength": 99999, // limits wins (first truthy)
    }))
    .unwrap();
    assert_eq!(m["id"], json!("claude-x"));
    assert_eq!(m["name"], json!("claude-x")); // id fallback → trimmed
    assert_eq!(m["provider"], json!("anthropic"));
    assert_eq!(m["upstreamProvider"], json!("anthropic"));
    assert_eq!(m["reasoning"], json!(true));
    assert_eq!(m["kind"], json!("imageToText"));
    assert_eq!(m["type"], json!("imageToText"));
    assert_eq!(m["inputModalities"], json!(["text", "image"]));
    assert_eq!(m["contextLength"], json!(200000));
    assert_eq!(m["maxOutputTokens"], json!(8192));
    assert_eq!(
        m["capabilities"],
        json!({"vision": true, "reasoning": true, "contextWindow": 200000,
               "maxOutput": 8192, "upstreamProvider": "anthropic"})
    );
    assert_eq!(
        m["compat"],
        json!({"supportsReasoningEffort": false, "cacheControlFormat": "anthropic"})
    );
}

#[test]
fn id_and_name_chains() {
    // slug wins over id.
    let m = normalize_kimchi_model(&json!({"slug": "s", "id": "i", "name": "n"})).unwrap();
    assert_eq!(m["id"], json!("s"));
    assert_eq!(m["name"], json!("n")); // name is truthy → used raw-trimmed
    // display_name wins; String() coercion for non-strings.
    let m = normalize_kimchi_model(&json!({
        "id": "x", "display_name": 42, "name": "ignored"
    }))
    .unwrap();
    assert_eq!(m["name"], json!("42"));
    // falsy display_name → falls to name.
    let m = normalize_kimchi_model(&json!({
        "id": "  raw id  ", "display_name": "", "name": "real"
    }))
    .unwrap();
    assert_eq!(m["id"], json!("raw id"));
    assert_eq!(m["name"], json!("real"));
    // all falsy → id (UNtrimmed) then trim.
    let m = normalize_kimchi_model(&json!({
        "id": "  spaced  ", "display_name": null, "name": 0
    }))
    .unwrap();
    assert_eq!(m["name"], json!("spaced"));
}

#[test]
fn number_coercion_chain() {
    // `limits.a || item.b || item.c` — first TRUTHY candidate only.
    let m = normalize_kimchi_model(&json!({
        "id": "m",
        "limits": {"context_window": 0},       // falsy → next
        "contextLength": "0x10",               // hex → 16
        "context_length": 777,                 // shadowed
    }))
    .unwrap();
    assert_eq!(m["contextLength"], json!(16));
    // truthy candidate coercing to NaN → normalized value undefined, but
    // the spread still carries the raw input prop.
    let m = normalize_kimchi_model(&json!({
        "id": "m", "contextLength": "abc", "context_length": 5
    }))
    .unwrap();
    assert_eq!(m["contextLength"], json!("abc")); // raw spread survives
    assert!(m["capabilities"].get("contextWindow").is_none());
    // bool true → 1.
    let m = normalize_kimchi_model(&json!({"id": "m", "contextLength": true})).unwrap();
    assert_eq!(m["contextLength"], json!(1));
    // non-object limits behaves like {}.
    let m = normalize_kimchi_model(&json!({
        "id": "m", "limits": "nope", "context_length": 42
    }))
    .unwrap();
    assert_eq!(m["contextLength"], json!(42));
    // negative max output passes through (no positivity check).
    let m = normalize_kimchi_model(&json!({
        "id": "m", "max_output_tokens": -1
    }))
    .unwrap();
    assert_eq!(m["maxOutputTokens"], json!(-1));
}

#[test]
fn spread_and_provider_edge() {
    // Input props preserved; normalized keys overwrite in place.
    let m = normalize_kimchi_model(&json!({
        "id": "m", "custom": {"a": 1}, "provider": " OpenAI "
    }))
    .unwrap();
    assert_eq!(m["custom"], json!({"a": 1}));
    // provider kept raw (untrimmed) — compat only for exact "anthropic".
    assert_eq!(m["provider"], json!(" OpenAI "));
    assert!(m.get("compat").is_none());
    // non-string provider → "".
    let m = normalize_kimchi_model(&json!({"id": "m", "provider": 7})).unwrap();
    assert_eq!(m["provider"], json!(""));
    assert!(m["capabilities"].get("upstreamProvider").is_none());
    // "Anthropic" (case) → no compat.
    let m = normalize_kimchi_model(&json!({"id": "m", "provider": "Anthropic"})).unwrap();
    assert!(m.get("compat").is_none());
}
