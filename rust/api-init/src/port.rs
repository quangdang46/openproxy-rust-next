//! The Rust port of `src/app/api/init/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler returning a web `Response` — the Response object cannot
//! cross the bridge. The binding below exists only so the generated
//! `lib.rs` compiles; `index.cjs` re-exports the JS original.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/init/route.js:2`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/init/route.js")
}
