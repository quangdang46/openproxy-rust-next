//! The Rust port of `src/app/api/oauth/zed/import/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): Next.js route
//! handler — `request.json()`, `fetchZedAuthenticatedUser` network call,
//! `randomUUID`, `createProviderConnection` DB write, `NextResponse.json`.
//! The binding below exists only so the generated `lib.rs` compiles;
//! `index.cjs` re-exports the JS original.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/oauth/zed/import/route.js:15`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn post(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `POST` from src/app/api/oauth/zed/import/route.js")
}
