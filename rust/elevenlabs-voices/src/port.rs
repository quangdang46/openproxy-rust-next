//! The Rust port — every export is `js_only`.
//!
//! `GET` stays JS-side (`js_only` in `rust-anything.json`): Next.js route handler — `getProviderConnections` DB read, `fetchElevenLabsVoices` network call, `Intl.DisplayNames`. All IO per ADR-0003.
//! The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/media-providers/tts/elevenlabs/voices/route.js:12`).
/// `js_only`: DB read + `fetchElevenLabsVoices` network call + `Intl.DisplayNames`
/// — the JS route keeps its own implementation; this stub only satisfies the
/// generated binding and must never be reached.
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: GET stays in JS (DB + network + Intl.DisplayNames)".to_string())
}
