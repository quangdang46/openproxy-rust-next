//! Typed unit tests for `normalize_locale` / `is_supported_locale`.

use i18n::{is_supported_locale, normalize_locale, DEFAULT_LOCALE, LOCALES, LOCALE_NAMES};

#[test]
fn zh_aliases() {
    assert_eq!(normalize_locale("zh"), "zh-CN");
    assert_eq!(normalize_locale("zh-CN"), "zh-CN");
    // "zh" is NOT a supported locale even though normalize accepts it.
    assert!(!is_supported_locale("zh"));
    assert!(is_supported_locale("zh-CN"));
}

#[test]
fn supported_tags_pass_through() {
    for tag in LOCALES {
        assert_eq!(normalize_locale(tag), *tag, "{tag}");
        assert!(is_supported_locale(tag), "{tag}");
    }
}

#[test]
fn unsupported_falls_back_to_en() {
    for tag in ["x", "", "EN", "en-US", "zh-TW ", "jp", "zh-HK"] {
        assert_eq!(normalize_locale(tag), DEFAULT_LOCALE, "{tag}");
        assert!(!is_supported_locale(tag), "{tag}");
    }
}

#[test]
fn data_tables_are_consistent() {
    assert_eq!(LOCALES.len(), 35);
    assert_eq!(LOCALE_NAMES.len(), LOCALES.len());
    for (tag, _) in LOCALE_NAMES {
        assert!(LOCALES.contains(tag), "name without locale: {tag}");
    }
}
