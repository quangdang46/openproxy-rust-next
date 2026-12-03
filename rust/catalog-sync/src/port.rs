//! The Rust port of `src/app/api/models/catalog-sync/`.
//!
//! `GET` and `POST` stay JS-side (`js_only` in rust-anything.json): both
//! are Next.js route handlers doing fs reads (`CATALOG_FILE`), sync-state
//! access and a catalog sync — all IO-bound — and return
//! `NextResponse.json`. There are no portable pure exports in this unit.
//!
//! `record` records 0 cases because `exports` is empty; the original
//! imports `next/server` which plain Node cannot resolve outside the
//! Next bundler anyway.

#![forbid(unsafe_code)]
