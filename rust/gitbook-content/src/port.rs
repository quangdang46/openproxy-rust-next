//! The Rust port of `gitbook/lib/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]



/// Port of `loadContent` (`gitbook/lib/content.js:14`).
pub fn load_content(
    lang: serde_json::Value,
    slug: Option<String>,
) -> Result<serde_json::Value, String> {
    let _ = (&lang, &slug);
    unimplemented!("port `loadContent` from gitbook/lib/content.js")
}
/// Port of `getAllSlugs` (`gitbook/lib/content.js:21`).
pub fn get_all_slugs(lang: Option<serde_json::Value>) -> Result<serde_json::Value, String> {
    let _ = &lang;
    unimplemented!("port `getAllSlugs` from gitbook/lib/content.js")
}
