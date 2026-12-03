//! The Rust port of `src/app/api/v1/models/info/`.
//!
//! All exports stay JS (`js_only` — see rust-anything.json): the unit is a
//! Next.js route module whose `OPTIONS`/`GET` handlers return `Response`
//! objects (`Response.json`, CORS headers). Response objects cannot cross
//! the JSON wire, so there is no portable surface; the stubs below exist
//! only to satisfy the generated bindings and must never be called.
//!
//! Note: the module-private helpers (`KIND_ENDPOINT`, `TTS_VOICES_API`,
//! `buildInfo`, `lookup`) contain the real logic — pure except for the
//! `PROVIDER_MODELS`/`AI_PROVIDERS`/`ALIAS_TO_ID`/`getModelKind` data deps —
//! but they are not exported, so the bridge cannot record or port them.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/v1/models/info/route.js:79`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/models/info/route.js")
}
/// Port of `GET` (`src/app/api/v1/models/info/route.js:86`).
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `GET` from src/app/api/v1/models/info/route.js")
}
