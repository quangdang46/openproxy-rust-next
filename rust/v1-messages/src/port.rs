//! The Rust port of `src/app/api/v1/messages/`.
//!
//! All exports of this unit are IO-bound Next.js route handlers and stay
//! JS-side — see `js_only` in rust-anything.json. The stubs below keep the
//! binding shape and always return the js_only error.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/v1/messages/route.js:19`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/messages/route.js")
}
/// Port of `POST` (`src/app/api/v1/messages/route.js:32`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/v1/messages/route.js")
}
