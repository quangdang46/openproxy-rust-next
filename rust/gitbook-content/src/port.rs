//! Pure cores ported from `gitbook/lib/content.js` (lang
//! fallback + slug-path shaping); filesystem reads/walks stay JS.
//! `isValidLang` itself is already ported in `rust/gitbook-constants`
//! (`is_valid_lang`) — the verdict is provided by `valid_lang`.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `DEFAULT_LANG` (`gitbook/constants/languages.js:9`).
pub const DEFAULT_LANG: &str = "en";

/// `loadContent` lang resolution (`content.js:15`): invalid
/// `lang` falls back to the default. `lang` arrives as a JSON
/// value (JS `isValidLang(lang)` also go-false for non-strings via
/// the already-ported Rust helper).
pub fn resolve_lang(lang: &Value, valid_lang: bool) -> String {
    let cand = lang.as_str().unwrap_or("");
    if valid_lang && !cand.is_empty() { cand.to_string() } else { DEFAULT_LANG.to_string() }
}

/// Sort key for one slug entry (`content.js:34-35`): the
/// `/`-joined relative path with `.md` stripped, index excluded.
pub fn slug_of(relative_path: &str) -> Option<Vec<String>> {
    if relative_path == "index.md" { return None; }
    let stripped = relative_path.strip_suffix(".md")?;
    Some(stripped.split('/').map(str::to_string).collect())
}

/// `getAllSlugs` ordering shape (`content.js:21-42`) over
/// already-walked relative paths: directories recurse in readdir
/// order — the caller keeps that order; here we preserve input
/// order, drop non-`.md`/`index.md`, and split on `/`.
pub fn slugs_from(relative_paths: &[String]) -> Vec<Value> {
    relative_paths.iter().filter_map(|p| slug_of(p)).map(|parts| json!(parts)).collect()
}

/// `loadContent` slug normalisation (`content.js:16`): array
/// slugs join with `/`, string slugs pass through.
pub fn slug_path(slug: &Value) -> String {
    match slug {
        Value::Array(a) => a.iter().map(|v| v.as_str().unwrap_or("")).collect::<Vec<_>>().join("/"),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

/// `loadContent` — fs IO; stays JS.
pub fn load_content(lang: Value, slug: Option<String>) -> Result<Value, String> {
    let _ = (&lang, &slug);
    Err("js_only: loadContent stays in JS (fs IO)".to_string())
}

/// `getAllSlugs` — fs IO; stays JS.
pub fn get_all_slugs(lang: Option<Value>) -> Result<Value, String> {
    let _ = &lang;
    Err("js_only: getAllSlugs stays in JS (fs walk)".to_string())
}
