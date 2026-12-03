//! The Rust port of `src/app/api/pxpipe/health/`.
//!
//! `POST` (and its `GET` alias) stay JS-side (`js_only` in
//! rust-anything.json): the handler awaits `runHealthCheck()` from
//! `@/lib/pxpipe/service.js` — service health probes over the network —
//! and wraps the result in `NextResponse.json`. There are no portable
//! pure exports in this unit.
//!
//! `record` cannot execute the original: `route.js` imports
//! `next/server`, whose subpath is not resolvable by plain Node outside
//! the Next bundler.

#![forbid(unsafe_code)]
