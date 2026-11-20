# Error body builder (`open-sse/utils/error.js`)

Status: **RUST_PASS** (partial) — `rust/error-utils` crate, N-API.

## Contract

- `buildErrorBody(statusCode, message)` — ported. `ERROR_TYPES` /
  `DEFAULT_ERROR_MESSAGES` tables embedded in Rust (mirrors
  `open-sse/config/errorConfig.js`). `statusCode` goes through JS
  `ToPropertyKey` (`"429"`, `[400]`, `true` all coerce); `statusCode >= 500`
  uses full JS `ToNumber` (strings/hex/radix/arrays/bools). Falsy `message`
  falls back to the table then `"An error occurred"`; truthy non-string
  `message` passes through unchanged.
- Stays JS (`js_only`): `errorResponse`, `writeStreamError`,
  `parseUpstreamError`, `createErrorResult`, `unavailableResponse`,
  `formatProviderError` — Response objects, async writers, executor hooks,
  `Date.now`.

## Verification

- Recorded diff: all `buildErrorBody` cases match (js_only exports report
  "missing" by design; corpus total 1445 incl. js_only).
- Manual smoke: numeric/string/unknown status codes, falsy message,
  server-error fallback — all correct.
- `cargo fmt`/`clippy -D warnings`/`cargo test` clean (3/3).
- Consumer tests (`econnreset-repro`, `codex-image-plan-gate`) 15/15 pass.
