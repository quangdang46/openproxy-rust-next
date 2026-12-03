//! The Rust port of `src/app/api/media-providers/tts/voices/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that parses the request URL, awaits `listTtsVoices()`
//! (provider network/fs IO) and builds a `NextResponse` — all IO-bound.
//! There are no portable pure exports in this unit.
//!
//! `record` cannot execute the original: `route.js` imports
//! `next/server`, whose subpath is not resolvable by plain Node
//! (Next 16 dropped the `next/server` export-map entry), so the module
//! cannot even be imported outside the Next bundler.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/media-providers/tts/voices/route.js:8`).
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `GET` from src/app/api/media-providers/tts/voices/route.js")
}
