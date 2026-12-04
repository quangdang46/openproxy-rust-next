//! Typed unit tests for the gitbook-constants helpers.

use serde_json::json;
use gitbook_constants::{get_language, get_navigation, is_valid_lang, t, Language, LANGUAGES};

#[test]
fn t_translation_and_fallback() {
    // Known translation key in English.
    assert_eq!(
        t(&json!("vi"), &json!("quickStart")),
        json!("Bắt đầu nhanh")
    );
    // Unknown lang falls back to English.
    assert_eq!(
        t(&json!("xx"), &json!("quickStart")),
        json!("Quick Start")
    );
    // Unknown key returns the key verbatim — any JSON type.
    assert_eq!(t(&json!("en"), &json!("nope")), json!("nope"));
    assert_eq!(t(&json!("en"), &json!(0)), json!(0));
    assert_eq!(t(&json!("en"), &json!(null)), json!(null));
}

#[test]
fn t_property_key_coercion() {
    // Array lang coerces via join → "en" is not reachable this way, but
    // a single-element array ["en"] joins to "en".
    assert_eq!(
        t(&json!(["en"]), &json!("faq")),
        json!("FAQ")
    );
    // Number/bool keys stringify before lookup, then return verbatim.
    assert_eq!(t(&json!("en"), &json!(true)), json!(true));
}

#[test]
fn navigation_shape() {
    let nav = get_navigation(&json!("ja"));
    assert_eq!(nav.len(), 6);
    assert_eq!(nav[0].key, "gettingStarted");
    assert_eq!(nav[0].title, "はじめに");
    assert_eq!(nav[0].items.len(), 3);
    assert_eq!(nav[0].items[0].key, "introduction");
    assert_eq!(nav[0].items[0].slug, "");
    assert_eq!(nav[0].items[1].slug, "getting-started/quick-start");
    // Unknown lang → English titles.
    let en = get_navigation(&json!("zz"));
    assert_eq!(en[0].title, "Getting Started");
}

#[test]
fn valid_lang_strict() {
    for code in ["en", "vi", "zh-CN", "es", "ja"] {
        assert!(is_valid_lang(&json!(code)), "{code}");
    }
    for code in ["EN", "en-US", "x", "", "en "] {
        assert!(!is_valid_lang(&json!(code)), "{code}");
    }
    // SameValueZero: no coercion — numbers/objects never match.
    assert!(!is_valid_lang(&json!(0)));
    assert!(!is_valid_lang(&json!({"a": "en"})));
    assert!(!is_valid_lang(&json!(null)));
}

#[test]
fn language_lookup() {
    let vi = get_language(&json!("vi"));
    assert_eq!(
        vi,
        Language { code: "vi", name: "Vietnamese", native: "Tiếng Việt", flag: "🇻🇳" }
    );
    // Fallback to first (en) for unknown and non-string codes.
    assert_eq!(get_language(&json!("zz")).code, "en");
    assert_eq!(get_language(&json!(0)).code, "en");
    assert_eq!(LANGUAGES.len(), 5);
}
