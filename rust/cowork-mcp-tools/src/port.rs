//! The Rust port of `src/app/api/cli-tools/cowork-mcp-tools/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that parses the request JSON, applies the SSRF guard
//! (`assertPublicUrl`/`isLocalRequest`), and awaits `probeMcp()` — three
//! sequential `fetch` calls with an `AbortController` timeout plus SSE
//! parsing — then builds a `NextResponse`. All IO-bound; there are no
//! portable pure exports in this unit.
//!
//! `record` cannot execute the original: `route.js` imports
//! `next/server`; `next/server` is not resolvable by plain Node
//! (Next 16 dropped that export-map entry), so the module cannot be
//! imported outside the Next bundler.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/cli-tools/cowork-mcp-tools/route.js:86`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/cli-tools/cowork-mcp-tools/route.js")
}
