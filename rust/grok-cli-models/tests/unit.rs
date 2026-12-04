//! Typed unit tests for `open-sse/services/grokCliModels.js`.

use grokclimodels_rs::parse_grok_cli_models;
use serde_json::{Value, json};

fn ids(models: &[Value]) -> Vec<String> {
    models
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn array_form_basic() {
    let out = parse_grok_cli_models(&json!([
        {"id": "  alpha  ", "name": "Alpha", "context_length": 128000,
         "max_output_tokens": 4096, "extra": true},
        "beta",                                   // string → {id}
        {"modelId": "gamma", "displayName": "Gamma"},
        {"slug": "delta"},
        {"id": "  "},                             // blank → dropped
        {"id": "eps", "name": ""},                // falsy name → id
        42,                                       // non-object → skipped
        ["x"],                                    // array item → skipped
        null,
        {"id": "alpha"},                          // dup id → skipped
    ]));
    assert_eq!(ids(&out), vec!["alpha", "beta", "gamma", "delta", "eps"]);
    assert_eq!(out[0]["name"], json!("Alpha"));
    assert_eq!(out[0]["contextLength"], json!(128000));
    assert_eq!(out[0]["maxOutputTokens"], json!(4096));
    assert_eq!(out[0]["extra"], json!(true));
    assert_eq!(out[1]["name"], json!("beta"));
    assert_eq!(out[2]["name"], json!("Gamma"));
    assert_eq!(out[4]["name"], json!("")); // "" is non-nullish → passes through
}

#[test]
fn envelope_and_map_forms() {
    // {data|models|results} — first non-nullish wins.
    let out = parse_grok_cli_models(&json!({"models": [{"id": "m1"}], "data": null}));
    assert_eq!(ids(&out), vec!["m1"]);
    // falsy-but-non-nullish `data` is taken (?? not ||).
    let out = parse_grok_cli_models(&json!({"data": 0, "models": [{"id": "m2"}]}));
    assert!(out.is_empty());
    // object map under `data`: keys become id fallback, entries in JS order.
    let out = parse_grok_cli_models(&json!({"data": {
        "zeta": {"name": "Zed"},
        "2": {"id": "two"},
        "10": {"id": "ten"},
        "alpha": {"display_name": "A"},
    }}));
    // index keys "2"/"10" first, then insertion order zeta, alpha
    assert_eq!(ids(&out), vec!["two", "ten", "zeta", "alpha"]);
    // non-object truthy value → []
    assert!(parse_grok_cli_models(&json!("str")).is_empty());
    assert!(parse_grok_cli_models(&json!(null)).is_empty());
}

#[test]
fn id_coercion_and_dedup() {
    let out = parse_grok_cli_models(&json!([
        {"id": 123},                          // String(123) → "123"
        {"id": true},                         // → "true"
        {"id": ["a", "b"]},                   // → "a,b"
        {"id": {"x": 1}},                     // → "[object Object]"
        {"id": "  padded  "},                 // trims → "padded"
        {"id": "padded"},                     // dup after trim → skipped
        {"model": "via-model"},
        {"id": "hex", "context_length": "0x10"},   // hex → 16
        {"id": "sci", "contextLength": "1e3"},     // → 1000
        {"id": "nan", "context_length": "abc"},    // NaN → no contextLength
        {"id": "neg", "max_output_tokens": -5},    // ≤0 → dropped
        {"id": "strmax", "max_output_tokens": "256"}, // → 256
    ]));
    assert_eq!(
        ids(&out),
        vec!["123", "true", "a,b", "[object Object]", "padded", "via-model",
             "hex", "sci", "nan", "neg", "strmax"]
    );
    assert_eq!(out[6]["contextLength"], json!(16));
    assert_eq!(out[7]["contextLength"], json!(1000));
    assert!(out[8].get("contextLength").is_none());
    assert!(out[9].get("maxOutputTokens").is_none());
    assert_eq!(out[10]["maxOutputTokens"], json!(256));
}

#[test]
fn grok_build_defaults() {
    let out = parse_grok_cli_models(&json!([
        {"id": "grok-build"},
        {"model": "grok-build"},  // id falls back to model → also grok-build → deduped
        {"id": "other", "context_length": 1},
    ]));
    assert_eq!(ids(&out), vec!["grok-build", "other"]);
    assert_eq!(out[0]["contextLength"], json!(500000));
    assert_eq!(out[0]["maxOutputTokens"], json!(64000));
    // explicit values win (truthy → ||= no-op)
    let out = parse_grok_cli_models(&json!([
        {"id": "grok-build", "context_length": 999, "max_output_tokens": 1},
    ]));
    assert_eq!(out[0]["contextLength"], json!(999));
    assert_eq!(out[0]["maxOutputTokens"], json!(1));
    // falsy explicit → overwritten
    let out = parse_grok_cli_models(&json!([
        {"id": "grok-build", "context_length": 0},
    ]));
    assert_eq!(out[0]["contextLength"], json!(500000));
}

#[test]
fn spread_preserves_props_and_order() {
    let out = parse_grok_cli_models(&json!([{
        "zzz": 1,
        "5": "five",
        "aaa": 2,
        "id": "m",
    }]));
    let keys: Vec<&str> = out[0].as_object().unwrap().keys().map(String::as_str).collect();
    // integer-index "5" first, then insertion order zzz, aaa, id, name
    assert_eq!(keys, vec!["5", "zzz", "aaa", "id", "name"]);
    // existing "id" position kept (insert overwrites in place)
    let out = parse_grok_cli_models(&json!([{"name": "N", "id": "m", "ctx": 1}]));
    let keys: Vec<&str> = out[0].as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["name", "id", "ctx"]);
    let _ = Value::Null;
}
