//! The Rust port of `src/app/api/auth/logout/`.
//!
//! All exports of this unit are IO-bound Next.js route handlers and stay
//! JS-side — see `js_only` in rust-anything.json. The stubs below keep the
//! binding shape and always return the js_only error.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/auth/logout/route.js:5`).
pub async fn post() -> Result<serde_json::Value, String> {
    unimplemented!("port `POST` from src/app/api/auth/logout/route.js")
}
