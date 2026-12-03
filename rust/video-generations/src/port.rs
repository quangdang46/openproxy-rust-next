//! The Rust port of `src/app/api/v1/videos/generations/`.
//!
//! Both exports stay JS-side (`js_only` in rust-anything.json): `OPTIONS`
//! returns a `Response` with CORS headers (a Response object cannot cross
//! the JSON wire), and `POST` delegates to `handleVideoCreate` — a Next.js
//! route handler doing DB/provider IO. There is no portable surface. The
//! bindings below exist only so the generated `lib.rs` compiles; they are
//! never reached because `index.cjs` re-exports the JS originals for
//! js_only exports at enable time.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/v1/videos/generations/route.js:3`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/v1/videos/generations/route.js")
}
/// Port of `POST` (`src/app/api/v1/videos/generations/route.js:14`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/v1/videos/generations/route.js")
}
