//! Locale normalization and support checks — `src/i18n/config.js`.
//!
//! Real-Rust port of the pure `config.js` exports of 9router
//! `src/i18n/`, migrated off the rust-anything JS-semantics scaffold.
//! Reference behavior: `js/9router/src/i18n/config.js` (which delegates
//! to this crate's `napi-compat` bridge).
//!
//! - [`normalize_locale`] — `normalizeLocale` (`config.js:79`): `"zh"` and
//!   `"zh-CN"` map to `"zh-CN"`, every other supported tag maps to
//!   itself, anything else falls back to [`DEFAULT_LOCALE`] (`"en"`).
//!   Note `"zh"` is accepted here even though it is not in [`LOCALES`].
//! - [`is_supported_locale`] — `isSupportedLocale` (`config.js:188`):
//!   `LOCALES.includes(locale)` — true exactly for a [`LOCALES`] member.
//!   `"zh"` is NOT in `LOCALES`, so `is_supported_locale("zh")` is
//!   `false` while `normalize_locale("zh")` is `"zh-CN"`.
//!
//! The `runtime.js` exports (`translate`, `getCurrentLocale`,
//! `onLocaleChange`, `initRuntimeI18n`, `reloadTranslations`) read or
//! mutate module state owned by browser-only code (`document`, `fetch`,
//! `MutationObserver`) and stay JS-only (`js_only` in
//! `rust-anything.json`).
//!
//! API boundary: `&str` in, `&str`/`bool` out. JS string equality is
//! UTF-16 code-unit equality; for the ASCII/BMP locale tags here Rust
//! `&str` equality is identical.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (96 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`&str` input.** Non-string JS inputs (numbers, objects, arrays,
//!   null) fall through to `"en"`/`false`; the typed API cannot
//!   represent them — callers pass strings only.
//! - **Lone-surrogate strings** are unrepresentable in `&str`; they could
//!   never `===` an ASCII locale tag anyway (same result).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/src/i18n/` keep working during the JS→Rust transition.
//! Slated for deletion — see `Cargo.toml`.

/// `DEFAULT_LOCALE` (`config.js`).
pub const DEFAULT_LOCALE: &str = "en";

/// `LOCALE_COOKIE` (`config.js`).
pub const LOCALE_COOKIE: &str = "locale";

/// `LOCALES` (`config.js:1-37`) — supported locale tags, in declaration
/// order (the order is part of the data even though
/// [`is_supported_locale`] only needs membership).
pub const LOCALES: &[&str] = &[
    "en", "vi", "zh-CN", "zh-TW", "ja", "pt-BR", "pt-PT", "ko", "es", "de", "fr", "he", "ar",
    "ru", "pl", "cs", "nl", "tr", "uk", "tl", "id", "km", "th", "hi", "bn", "ur", "ro", "sv",
    "it", "el", "hu", "fi", "da", "no", "fa",
];

/// `LOCALE_NAMES` (`config.js:41-77`) — display names per locale tag.
pub const LOCALE_NAMES: &[(&str, &str)] = &[
    ("en", "English"),
    ("vi", "Tiếng Việt"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
    ("ja", "日本語"),
    ("pt-BR", "Português (Brasil)"),
    ("pt-PT", "Português (Portugal)"),
    ("ko", "한국어"),
    ("es", "Español"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("he", "עברית"),
    ("ar", "العربية"),
    ("ru", "Русский"),
    ("pl", "Polski"),
    ("cs", "Čeština"),
    ("nl", "Nederlands"),
    ("tr", "Türkçe"),
    ("uk", "Українська"),
    ("tl", "Tagalog"),
    ("id", "Indonesia"),
    ("th", "ไทย"),
    ("km", "ខ្មែរ"),
    ("hi", "हिन्दी"),
    ("bn", "বাংলা"),
    ("ur", "اردو"),
    ("ro", "Română"),
    ("sv", "Svenska"),
    ("it", "Italiano"),
    ("el", "Ελληνικά"),
    ("hu", "Magyar"),
    ("fi", "Suomi"),
    ("da", "Dansk"),
    ("no", "Norsk"),
    ("fa", "فارسی"),
];

/// Port of `normalizeLocale` (`src/i18n/config.js:79`).
///
/// Returns `"zh-CN"` for `"zh"`/`"zh-CN"`, the input itself when it is a
/// [`LOCALES`] member, and [`DEFAULT_LOCALE`] otherwise. The return value
/// borrows from `locale` when it passes through.
pub fn normalize_locale(locale: &str) -> &str {
    if locale == "zh" || locale == "zh-CN" {
        return "zh-CN";
    }
    if LOCALES.contains(&locale) {
        return locale;
    }
    DEFAULT_LOCALE
}

/// Port of `isSupportedLocale` (`src/i18n/config.js:188`).
///
/// `LOCALES.includes(locale)` — true exactly for a [`LOCALES`] member.
/// `"zh"` is not a member (see [`normalize_locale`]).
pub fn is_supported_locale(locale: &str) -> bool {
    LOCALES.contains(&locale)
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
