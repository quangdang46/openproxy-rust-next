//! The Rust port of `src/app/api/v1/audio/transcriptions/`.
//!
//! Every export stays JS-side (`js_only` in rust-anything.json): `OPTIONS`
//! returns a CORS `Response` and `POST` is a thin wrapper delegating to
//! `handleStt` (`src/sse/handlers/stt.js`) — provider dispatch, request
//! parsing and response streaming are all IO-bound. The `Err` stubs below
//! exist only so the generated bindings compile; `enable` must rewire both
//! exports to the JS originals.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/v1/audio/transcriptions/route.js:6`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/audio/transcriptions/route.js")
}
/// Port of `POST` (`src/app/api/v1/audio/transcriptions/route.js:17`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/v1/audio/transcriptions/route.js")
}
