//! The Rust port of `src/app/api/providers/client/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler — `request.url` parsing, `getProviderConnections` /
//! `backfillCodexEmails` DB+OAuth IO, `NextResponse.json` — all framework IO.
//! The binding below exists only so the generated `lib.rs` compiles;
//! `index.cjs` re-exports the JS original.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/providers/client/route.js:78`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn get(
    request: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&request, &stdout);
    unimplemented!("port `GET` from src/app/api/providers/client/route.js")
}
