//! The Rust port — every export is `js_only`.
//!
//! `GET` stays JS-side (`js_only` in `rust-anything.json`): Next.js route handler — `cookies()`, OIDC discovery/token/JWKS fetches, `setDashboardAuthCookie`. All IO per ADR-0003.
//! The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]


/// Port of `GET` (`src/app/api/auth/oidc/callback/route.js:20`).
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    unimplemented!("port `GET` from src/app/api/auth/oidc/callback/route.js")
}
