//! The Rust port of `src/app/api/media-providers/tts/minimax/voices/`.
//!
//! Every export of this unit is IO-bound (HTTP fetch, SQLite/DB access,
//! process/env, or Next.js `NextResponse`). Per the migration rules those
//! stay in JS — see `js_only` in `rust-anything.json`. No pure exported
//! function exists to port; private helpers noted in the status fragment.

#![forbid(unsafe_code)]
