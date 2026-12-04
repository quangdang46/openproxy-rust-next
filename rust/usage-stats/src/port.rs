//! The Rust port of `src/app/api/usage/stats/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it parses
//! `?period=` (validated against module-private `VALID_PERIODS`), awaits
//! `getUsageStats(period)` (`@/lib/usageDb` — SQLite/JSON IO) and returns
//! `NextResponse.json`. The binding below exists only so the generated
//! `lib.rs` compiles; it returns `Err` and is never the source of truth —
//! `enable` rewires the JS original for js_only exports.

#![forbid(unsafe_code)]

/// Port of `GET` (`src/app/api/usage/stats/route.js:8`).
///
/// `js_only`: Next.js route handler — period validation + usageDb read +
/// `NextResponse.json`; IO-bound.
pub async fn get(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err(
        "js_only: GET is a Next.js route handler (usageDb IO + NextResponse), stays JS-side"
            .to_string(),
    )
}
