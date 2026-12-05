//! Typed domain tests for the five antigravity helper exports.

use executors_antigravity_rs::{
    ImageConfig, REQUEST_BLACKLIST, SanitizedName, is_image_model, parse_image_config,
    sanitize_function_name, strip_blacklisted, uuid_from_seed,
};
use serde_json::{Value, json};

#[test]
fn sanitize_name_allowed_characters_and_prefix() {
    let name = json!("9 bad/name");
    assert_eq!(
        sanitize_function_name(&name).unwrap(),
        SanitizedName::WellFormed("_9_bad_name".into())
    );
    // Leading letter and `_` need no prefix; dots/colons/dashes survive.
    for (input, expected) in [
        ("ok", "ok"),
        ("_ok", "_ok"),
        ("a.b:c-d", "a.b:c-d"),
        ("1", "_1"),
    ] {
        assert_eq!(
            sanitize_function_name(&json!(input)).unwrap(),
            SanitizedName::WellFormed(expected.into())
        );
    }
}

#[test]
fn sanitize_name_falsy_and_truncation() {
    for falsy in [json!(null), json!(false), json!(0), json!("")] {
        assert_eq!(
            sanitize_function_name(&falsy).unwrap(),
            SanitizedName::WellFormed("_unknown".into())
        );
    }
    let long = "a".repeat(80);
    let out = sanitize_function_name(&json!(long)).unwrap().into_string();
    assert_eq!(out, "a".repeat(64));
}

#[test]
fn sanitize_name_counts_utf16_units() {
    // Each emoji is two UTF-16 units; replacement is per surrogate half.
    let out = sanitize_function_name(&json!("ok👍")).unwrap().into_string();
    assert_eq!(out, "ok__");
    // A lone surrogate in the input is replaced, never kept.
    let out = sanitize_function_name(&json!("a\u{d800}b"))
        .unwrap()
        .into_string();
    assert_eq!(out, "a_b");
}

#[test]
fn sanitize_name_rejects_truthy_non_strings() {
    for bad in [json!({}), json!([]), json!(true), json!(7)] {
        assert_eq!(
            sanitize_function_name(&bad).unwrap_err(),
            "name.replace is not a function"
        );
    }
}

#[test]
fn strip_blacklisted_removes_all_seven_fields() {
    let mut body = json!({
        "model": "gemini-3",
        "output_config": 1,
        "thinking": true,
        "reasoning_effort": "high",
        "reasoning": {},
        "enable_thinking": false,
        "thinking_budget": 100,
        "thinkingConfig": {},
        "nested": {"thinking": "kept"}
    });
    assert_eq!(REQUEST_BLACKLIST.len(), 7);
    let out = strip_blacklisted(body.clone()).unwrap();
    assert_eq!(
        out,
        json!({"model": "gemini-3", "nested": {"thinking": "kept"}})
    );
    assert_eq!(body["thinking"], json!(true)); // owned input untouched
    assert_eq!(
        strip_blacklisted(json!(null)).unwrap_err(),
        "Cannot convert undefined or null to object"
    );
    // Boxed primitives survive unchanged (delete is a no-op).
    assert_eq!(strip_blacklisted(json!(0)).unwrap(), json!(0));
    assert_eq!(strip_blacklisted(json!("x")).unwrap(), json!("x"));
}

#[test]
fn image_model_patterns() {
    for model in [
        "gemini-3-flash-image",
        "imagen-4",
        "image-generation-16x9",
        "MIXED/IMAGE",
    ] {
        assert!(is_image_model(&json!(model)), "{model}");
    }
    for model in ["gemini-3-pro", "", "picture", "text"] {
        assert!(!is_image_model(&json!(model)), "{model}");
    }
    assert!(!is_image_model(&Value::Null));
}

#[test]
fn image_config_suffixes() {
    for (model, expected) in [
        ("gemini-3.1-flash-image-16x9", "16:9"),
        ("gemini-3.1-flash-image-1024x768", "4:3"),
        ("gemini-image-1920x1080", "16:9"),
        ("model-1200x1200", "1:1"),
        ("no-suffix", "1:1"),
        ("model-16x9-extra", "1:1"),
        ("model-16X9", "1:1"),
    ] {
        let cfg = parse_image_config(&json!(model)).unwrap();
        assert_eq!(cfg.aspect_ratio, expected, "{model}");
        assert_eq!(cfg.to_value(), json!({"aspectRatio": expected}));
    }
}

#[test]
fn image_config_errors() {
    assert_eq!(
        parse_image_config(&Value::Null).unwrap_err(),
        "Cannot read properties of null (reading 'match')"
    );
    for bad in [json!(0), json!({}), json!(true)] {
        assert_eq!(
            parse_image_config(&bad).unwrap_err(),
            "model.match is not a function"
        );
    }
}

#[test]
fn uuid_is_deterministic_and_versioned() {
    assert_eq!(
        uuid_from_seed(None),
        "ac0a3dfd-6ddd-5209-a2ce-cff6ee5fe65e"
    );
    assert_eq!(
        uuid_from_seed(Some("")),
        uuid_from_seed(None)
    );
    assert_eq!(
        uuid_from_seed(Some("x")),
        "2d711642-b726-5044-8162-7ca9fbac32f5"
    );
    let u = uuid_from_seed(Some("antigravity:conversation:abc"));
    assert_eq!(u.len(), 36);
    assert_eq!(u.as_bytes()[14], b'5');
    assert!(matches!(u.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
}

#[test]
fn image_config_type_is_exported() {
    let cfg = ImageConfig {
        aspect_ratio: "4:3".into(),
    };
    assert_eq!(cfg.to_value(), json!({"aspectRatio": "4:3"}));
}
