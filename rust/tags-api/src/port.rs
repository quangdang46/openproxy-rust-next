//! The Rust port of `src/app/api/tags/`.
//!
//! All exports stay JS (`js_only` — see rust-anything.json): the unit is a
//! Next.js route module whose `OPTIONS`/`GET` handlers return `Response`
//! objects (CORS headers and a JSON body of the static `ollamaModels` config).
//! Response objects cannot cross the JSON wire, so there is no portable
//! surface; the stubs below exist only to satisfy the generated bindings and
//! must never be called.

#![forbid(unsafe_code)]



/// Port of `OPTIONS` (`src/app/api/tags/route.js:9`).
pub async fn options() -> Result<serde_json::Value, String> {
    unimplemented!("port `OPTIONS` from src/app/api/tags/route.js")
}
/// Port of `GET` (`src/app/api/tags/route.js:13`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/tags/route.js")
}
