//! The Rust port of `src/app/api/auth/reset-password/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that awaits `updateSettings({ password: null })` — a SQLite
//! write through `@/lib/localDb` — and builds a `NextResponse`. All IO-bound.
//! The binding below exists only so the generated `lib.rs` compiles; it is
//! never reached because `index.cjs` re-exports the JS original for
//! js_only exports at enable time.

#![forbid(unsafe_code)]


/// Port of `POST` (`src/app/api/auth/reset-password/route.js:6`).
pub async fn post() -> Result<serde_json::Value, String> {
    unimplemented!("port `POST` from src/app/api/auth/reset-password/route.js")
}
