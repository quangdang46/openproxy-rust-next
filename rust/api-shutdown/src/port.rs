//! The Rust port of `src/app/api/shutdown/`.
//!
//! `POST` stays JS-side (`js_only` in rust-anything.json): it checks
//! `process.env.NODE_ENV`, reads `process.env.SHUTDOWN_SECRET` and the
//! `authorization` header via `next/headers`, then schedules
//! `process.exit(0)` after a 500ms `setTimeout`. Env/headers/process/timer
//! IO → the binding below exists only so the generated `lib.rs` compiles;
//! it returns `Err` and is never the source of truth — `enable` rewires
//! the JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `POST` (`src/app/api/shutdown/route.js:4`).
///
/// `js_only`: Next.js route handler — `process.env` + `next/headers` auth +
/// `process.exit`/`setTimeout`; IO/env-bound.
pub async fn post() -> Result<serde_json::Value, String> {
    Err("js_only: POST is a Next.js route handler (env + next/headers + process.exit), stays JS-side".to_string())
}
