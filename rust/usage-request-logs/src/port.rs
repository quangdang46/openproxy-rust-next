//! The Rust port of `src/app/api/usage/request-logs/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it awaits
//! `getRecentLogs(200)` (`@/lib/usageDb` — SQLite/JSON IO) and returns
//! `NextResponse.json`. The binding below exists only so the generated
//! `lib.rs` compiles; it returns `Err` and is never the source of truth —
//! `enable` rewires the JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/usage/request-logs/route.js:4`).
///
/// `js_only`: Next.js route handler — `getRecentLogs` DB read +
/// `NextResponse.json`; IO-bound.
pub async fn get() -> Result<serde_json::Value, String> {
    Err(
        "js_only: GET is a Next.js route handler (@/lib/usageDb IO + NextResponse), stays JS-side"
            .to_string(),
    )
}
