//! The Rust port of `src/app/api/health/`.
//!
//! `GET`/`OPTIONS` stay JS-side (`js_only` in rust-anything.json): they are
//! Next.js route handlers returning `NextResponse` — the Response object
//! cannot cross the bridge. The bindings below exist only so the generated
//! `lib.rs` compiles; `index.cjs` re-exports the JS originals.

#![forbid(unsafe_code)]



/// Port of `GET` (`src/app/api/health/route.js:9`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/health/route.js")
}
/// Port of `OPTIONS` (`src/app/api/health/route.js:13`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/health/route.js")
}
