//! The Rust port of `src/app/api/auth/saml/start/`.
//!
//! All exports of this unit are IO-bound Next.js route handlers and stay
//! JS-side — see `js_only` in rust-anything.json. The stubs below keep the
//! binding shape and always return the js_only error.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/auth/saml/start/route.js:7`).
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `GET` from src/app/api/auth/saml/start/route.js")
}
