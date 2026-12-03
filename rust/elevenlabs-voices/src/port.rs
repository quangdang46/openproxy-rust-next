//! The Rust port — every export is `js_only`.
//!
//! `GET` stays JS-side (`js_only` in `rust-anything.json`): Next.js route handler — `getProviderConnections` DB read, `fetchElevenLabsVoices` network call, `Intl.DisplayNames`. All IO per ADR-0003.
//! The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/media-providers/tts/elevenlabs/voices/route.js:12`).
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `GET` from src/app/api/media-providers/tts/elevenlabs/voices/route.js")
}
