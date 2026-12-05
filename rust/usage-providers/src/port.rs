//! The Rust port of `src/app/api/usage/providers/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it awaits
//! `getDistinctProviders()` (`@/lib/requestDetailsDb`) and
//! `getProviderNodes()` (`@/lib/localDb`) — SQLite IO — then maps ids to
//! display names and returns `NextResponse.json`. The binding below exists
//! only so the generated `lib.rs` compiles; it returns `Err` and is never
//! the source of truth — `enable` rewires the JS original for js_only
//! exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/usage/providers/route.js:10`).
///
/// `js_only`: Next.js route handler — requestDetailsDb/localDb reads +
/// provider constants + `NextResponse.json`; IO-bound.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET is a Next.js route handler (requestDetailsDb/localDb IO + NextResponse), stays JS-side".to_string())
}
