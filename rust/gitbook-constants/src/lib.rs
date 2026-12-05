//! GitBook constants — i18n navigation helpers.
//!
//! Real-Rust port of `gitbook/constants/` (`languages.js`,
//! `docsConfig.js`), migrated off the rust-anything JS-semantics
//! scaffold. Exports:
//! - `t(lang, key)` — `TRANSLATIONS[lang]?.[key] ||
//!   TRANSLATIONS["en"][key] || key` (`docsConfig.js:217`).
//! - `get_navigation(lang)` — localized nav tree (`docsConfig.js:222`).
//! - `is_valid_lang(code)` — `LANG_CODES.includes(code)`
//!   (`languages.js:13`).
//! - `get_language(code)` — language record, falling back to the first
//!   (`en`) entry (`languages.js:17`).
//!
//! The data tables (`LANGUAGES`, `NAV_STRUCTURE`, `TRANSLATIONS`) are
//! embedded in `src/data.rs` / the `LANGUAGES` const below — they were
//! `const` exports in JS.
//!
//! API boundary: arguments are `&serde_json::Value` — the parsed JS
//! arguments — because JS coerces them with `ToPropertyKey`/`ToString`
//! (numbers, arrays, objects all stringify before lookup). `t`
//! returns `Value` because the fallback is the *original* `key`
//! argument, which may be any JSON value.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (124 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`Object.prototype` member keys.** JS `TRANSLATIONS["__proto__"]`
//!   / `["constructor"]` reach live prototype members (truthy
//!   non-strings); the typed lookup on the JSON table misses and falls
//!   back to `en`/the key. Unreachable for real lang/key pairs.
//! - **`String(number)` formatting** approximates JS
//!   `Number.prototype.toString` (no exponent notation); identical for
//!   the integer keys this data sees.
//! - **Wire markers** (`$undefined`, `$utf16`, …) are plain objects to
//!   real callers; the marker-aware helpers are kept so recorded
//!   corpora still behave.
//!
//! ## Transition artifacts
//!
//! `src/{js,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

mod data;

use data::{nav_structure, translations};
use serde::Serialize;
use serde_json::Value;

pub const DEFAULT_LANG: &str = "en";

/// One entry of the JS `LANGUAGES` const (`languages.js`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
    pub native: &'static str,
    pub flag: &'static str,
}

/// The JS `LANGUAGES` const (`languages.js`).
pub const LANGUAGES: &[Language] = &[
    Language { code: "en", name: "English", native: "English", flag: "🇺🇸" },
    Language { code: "vi", name: "Vietnamese", native: "Tiếng Việt", flag: "🇻🇳" },
    Language { code: "zh-CN", name: "Chinese (Simplified)", native: "简体中文", flag: "🇨🇳" },
    Language { code: "es", name: "Spanish", native: "Español", flag: "🇪🇸" },
    Language { code: "ja", name: "Japanese", native: "日本語", flag: "🇯🇵" },
];

// ---------------------------------------------------------------------------
// JS semantics helpers (plain-JSON subset; marker helpers kept for parity)
// ---------------------------------------------------------------------------

fn is_undefined(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// Approximation of JS `String(number)` — see divergences.
fn js_number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if n == n.trunc() && n.abs() < 1e21 {
        format!("{n:.0}")
    } else {
        format!("{n}")
    }
}

/// `v` as a JS number (`$num` marker or plain number).
fn as_number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Object(o) if o.len() == 1 => o.get("$num").and_then(|x| x.as_f64()),
        _ => None,
    }
}

/// JS `ToString` for `Array.prototype.join`/template elements:
/// null/undefined → "", objects → "[object Object]" (markers excepted).
fn elem_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(_) => as_number(v).map(js_number_to_string).unwrap_or_default(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(elem_to_string).collect::<Vec<_>>().join(","),
        Value::Object(o) => {
            if is_undefined(v) {
                String::new()
            } else if let Some(Value::String(s)) =
                (o.len() == 1).then(|| o.get("$utf16")).flatten()
            {
                s.clone()
            } else if o.len() == 1 {
                if let Some(n) = as_number(v) {
                    js_number_to_string(n)
                } else {
                    "[object Object]".to_string()
                }
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS `ToPropertyKey` for `obj[key]` bracket access (hint-string
/// ToPrimitive).
fn prop_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(_) => as_number(v).map(js_number_to_string).unwrap_or_default(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(a) => a.iter().map(elem_to_string).collect::<Vec<_>>().join(","),
        Value::Object(o) => {
            if is_undefined(v) {
                "undefined".to_string()
            } else if let Some(Value::String(s)) =
                (o.len() == 1).then(|| o.get("$utf16")).flatten()
            {
                s.clone()
            } else if o.len() == 1 {
                if let Some(n) = as_number(v) {
                    js_number_to_string(n)
                } else {
                    "[object Object]".to_string()
                }
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS truthiness (`||`, `&&`, `!`).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(_) => as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Object(_) => !is_undefined(v),
        Value::Array(_) => true,
    }
}

/// Strict string equality (`Array.prototype.includes` /
/// `SameValueZero`): only an actual string (or `$utf16` marker) equal
/// to `s` matches — no coercion.
fn strict_string_eq(v: &Value, s: &str) -> bool {
    match v {
        Value::String(x) => x == s,
        Value::Object(o) if o.len() == 1 => o
            .get("$utf16")
            .and_then(Value::as_str)
            .is_some_and(|u| u == s),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Typed API
// ---------------------------------------------------------------------------

/// Port of `t` (`gitbook/constants/docsConfig.js:217`).
///
/// `TRANSLATIONS[lang]?.[key] || TRANSLATIONS[DEFAULT_LANG][key] || key`.
/// Returns the matched translation, else the *original* `key` argument
/// (which may be any JSON value — hence `Value`).
pub fn t(lang: &Value, key: &Value) -> Value {
    let tr = translations();
    let lang_key = prop_key(lang);
    let key_key = prop_key(key);

    // TRANSLATIONS[lang]?.[key]
    let first = tr
        .get(&lang_key)
        .filter(|v| !v.is_null() && !is_undefined(v))
        .and_then(|o| o.get(&key_key));
    if first.is_some_and(js_truthy) {
        return first.cloned().unwrap_or(Value::Null);
    }

    // TRANSLATIONS[DEFAULT_LANG][key]
    let fallback = tr.get(DEFAULT_LANG).and_then(|o| o.get(&key_key));
    if fallback.is_some_and(js_truthy) {
        return fallback.cloned().unwrap_or(Value::Null);
    }

    key.clone()
}

/// One item of a localized nav section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NavItem {
    pub key: String,
    pub slug: String,
    pub title: String,
}

/// One section of the localized nav tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NavSection {
    pub key: String,
    pub title: String,
    pub items: Vec<NavItem>,
}

/// Port of `getNavigation` (`gitbook/constants/docsConfig.js:222`):
/// `NAV_STRUCTURE.map(section => ({ key, title: t(lang, key), items:
/// items.map(item => ({ key, slug, title: t(lang, key) })) }))`.
pub fn get_navigation(lang: &Value) -> Vec<NavSection> {
    let nav = nav_structure();
    let sections = nav.as_array().cloned().unwrap_or_default();
    let mut out = Vec::with_capacity(sections.len());
    for section in &sections {
        let s_key = section.get("key").cloned().unwrap_or(Value::Null);
        let title = title_of(t(lang, &s_key));
        let items = section
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut mapped = Vec::with_capacity(items.len());
        for item in &items {
            let i_key = item.get("key").cloned().unwrap_or(Value::Null);
            let slug = item
                .get("slug")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let i_title = title_of(t(lang, &i_key));
            mapped.push(NavItem {
                key: prop_key(&i_key),
                slug,
                title: i_title,
            });
        }
        out.push(NavSection {
            key: prop_key(&s_key),
            title,
            items: mapped,
        });
    }
    out
}

/// `t()` results for nav keys are always strings in practice (the keys
/// are string literals); coerce defensively via `ToPropertyKey`.
fn title_of(v: Value) -> String {
    match v {
        Value::String(s) => s,
        other => prop_key(&other),
    }
}

/// Port of `isValidLang` (`gitbook/constants/languages.js:13`):
/// `LANG_CODES.includes(code)` — strict string equality, no coercion.
pub fn is_valid_lang(code: &Value) -> bool {
    LANGUAGES.iter().any(|l| strict_string_eq(code, l.code))
}

/// Port of `getLanguage` (`gitbook/constants/languages.js:17`): the
/// matching `LANGUAGES` entry, or the first (`en`) entry as fallback.
pub fn get_language(code: &Value) -> Language {
    LANGUAGES
        .iter()
        .find(|l| strict_string_eq(code, l.code))
        .or_else(|| LANGUAGES.first())
        .copied()
        .unwrap_or(Language {
            code: DEFAULT_LANG,
            name: "English",
            native: "English",
            flag: "🇺🇸",
        })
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
