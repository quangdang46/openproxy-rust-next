//! The Rust port of `src/app/api/auth/status/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that awaits `cookies()`, `getSettings()`,
//! `getDashboardAuthSession()` and builds a `NextResponse` — all IO-bound.
//! The binding below exists only so the generated `lib.rs` compiles; it
//! returns `Err` and is never the source of truth — `enable` rewires the
//! JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/auth/status/route.js:8`).
///
/// `js_only`: Next.js route handler — awaits `cookies()`, `getSettings()`,
/// `getDashboardAuthSession()` and returns `NextResponse.json`; all IO-bound.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET is a Next.js route handler (NextResponse + IO), stays JS-side".to_string())
}
