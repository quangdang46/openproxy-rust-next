//! The Rust port of `src/app/api/media-providers/tts/deepgram/voices/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/media-providers/tts/deepgram/voices/route.js:11`).
/// `js_only`: `getProviderConnections` DB read + `fetch` api.deepgram.com +
/// `Intl.DisplayNames` — the JS route keeps its own implementation; this stub
/// only satisfies the generated binding and must never be reached.
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: GET stays in JS (DB + network + Intl.DisplayNames)".to_string())
}
