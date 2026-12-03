//! The Rust port of `src/app/api/oauth/cursor/import/`.
//!
//! `POST`/`GET` stay JS-side (`js_only` in rust-anything.json): Next.js route
//! handlers — `request.json()`, `CursorService` validation, `createProviderConnection`
//! DB write, `NextResponse.json`. The bindings below exist only so the
//! generated `lib.rs` compiles; `index.cjs` re-exports the JS originals.

#![forbid(unsafe_code)]



/// Port of `POST` (`src/app/api/oauth/cursor/import/route.js:13`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn post(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `POST` from src/app/api/oauth/cursor/import/route.js")
}
/// Port of `GET` (`src/app/api/oauth/cursor/import/route.js:77`).
pub async fn get() -> Result<serde_json::Value, String> {
    unimplemented!("port `GET` from src/app/api/oauth/cursor/import/route.js")
}
