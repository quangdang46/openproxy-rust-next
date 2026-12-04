# rust/account-fallback — real-API conversion notes

Unit: `open-sse/services/accountFallback.js` → crate `rust/account-fallback`.
Converted to the real-API + `napi-compat` pattern (see
`docs/migration/real-crate-migration.md` §2/§6/§6a).

## Status: conversion complete

- All 14 function exports have typed Rust APIs in `src/lib.rs`
  (`quota_cooldown`, `check_fallback_error`, `fallback_decision`,
  `is_account_unavailable`, `get_unavailable_until`,
  `get_earliest_rate_limited_until`, `get_earliest_model_lock_until`,
  `is_model_lock_active`, `build_model_lock_update`,
  `apply_error_state`, `format_retry_after`,
  `filter_available_accounts`, `get_quota_cooldown` — see lib.rs for the
  exact list).
- `MODEL_LOCK_PREFIX`/`MODEL_LOCK_ALL` remain JS-side literals (const
  exports, not functions).
- Time-dependent exports take an explicit `now_ms`; the JS wrapper
  injects `Date.now()`.
- Shared pure helpers live in always-compiled `src/time.rs` (V8
  `Date.parse`/ISO subset, `time_clip`, civil-date math) and
  `src/num.rs` (`js_str_to_number`, decimal-literal check), used by both
  the typed API and the `napi-compat` scaffold (`src/port.rs`).

## Verification

- `cargo build` / `cargo test` (default): 8 unit tests pass.
- `cargo build --features napi-compat`: compat `.node` still builds.
- `tests/recorded.rs`: **1622/1863 replayed, 0 failures, 241 skipped**
  (JS-only coercions/markers: `$bigint`, non-`&str` model args, throw
  recordings).

## Remaining work

- None for this crate. Sunset path per Cargo.toml: delete the
  `napi-compat` feature, `src/{js,utf16,port,napi}.rs`, `index.cjs`,
  and the JS wrapper once openproxy consumes the real API
  (AGENTS.md rules 4–5).
