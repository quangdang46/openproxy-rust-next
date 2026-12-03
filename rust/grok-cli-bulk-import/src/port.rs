//! The Rust port — every export is `js_only`.
//!
//! `POST` stays JS-side (`js_only` in `rust-anything.json`): Next.js route handler — `request.json()`, per-account `createProviderConnection` DB writes, `Date.now()`-based `expiresIn`, and OIDC helper calls. All IO per ADR-0003. The stubs exist so the generated bindings compile; `index.cjs` re-exports the JS originals.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/oauth/grok-cli/bulk-import/route.js:21`).
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `POST` from src/app/api/oauth/grok-cli/bulk-import/route.js")
}
