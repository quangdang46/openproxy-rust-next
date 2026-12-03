//! The Rust port of `src/app/api/oauth/xiaomi-mimo/login/status/`.
//!
//! `GET` stays JS-side (`js_only` in rust-anything.json): it is a Next.js
//! route handler that reads the `state` query param, resolves the login
//! session from the httpOnly session cookie (`sessionFromRequest`,
//! `readSessionIdentity`, `attachSessionCookie` — all IO/state-bound) and
//! returns `NextResponse.json` with cookie mutation. There are no portable
//! pure exports in this unit.
//!
//! `record` records 0 cases because `exports` is empty; the original
//! imports `next/server` which plain Node cannot resolve outside the
//! Next bundler anyway.

#![forbid(unsafe_code)]
