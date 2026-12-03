//! The Rust port — every export is `js_only`.
//!
//! `OPTIONS`/`POST` stay JS-side (`js_only` in `rust-anything.json`): `OPTIONS` returns a bare `Response` (unverifiable per ADR-0003); `POST` delegates to `handleChat` — request/response pipeline IO.
//! The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/v1/responses/compact/route.js:13`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/responses/compact/route.js")
}
/// Port of `POST` (`src/app/api/v1/responses/compact/route.js:27`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/v1/responses/compact/route.js")
}
