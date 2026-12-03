//! The Rust port of `src/app/api/headroom/status/`.
//!
//! All exports of this unit are IO-bound Next.js route handlers and stay
//! JS-side — see `js_only` in rust-anything.json. The stubs below keep the
//! binding shape and always return the js_only error.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/headroom/status/route.js:8`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/headroom/status/route.js")
}
