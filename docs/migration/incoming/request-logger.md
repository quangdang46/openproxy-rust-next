# request-logger — open-sse/utils/requestLogger.js (all js_only)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/requestLogger.js` (`createRequestLogger`, `logError`, `logRequest`, `logResponse` — all js_only) | behavioral-spec — n/a (IO-bound logging) | local | no (pending enable) | record 0 cases; gate fails only `recording`+`behavior` (empty recording, expected per ADR-0003) | PARTIAL |

Notes: Every export is IO-bound or a vacuous no-op, correctly js_only:
- `createRequestLogger` (requestLogger.js:117) lazily imports
  `fs`/`path`, resolves `LOGS_DIR` under the data dir, and returns a
  logger closure — IO + closure state cannot cross the bridge.
- `logError` (requestLogger.js:234) appends JSON lines to
  `~/.9router/logs/<provider>-<date>.log` via `fs.appendFileSync`.
- `logRequest`/`logResponse` (requestLogger.js:232-233) are exported
  no-ops — the bridge keeps return-nothing functions in JS because a
  Rust port that does nothing would pass vacuously.
`exports: []`; port.rs holds compiling `Err("js_only: …")` stubs so
`index.cjs` loads. Gate: fmt/clippy/test/unsafe/lockfile/ported/size/
error-cases/panics/build/api all pass; only `recording`/`behavior`
fail, which is impossible with zero portable exports (same convention
as api-health/api-init). Nothing portable exists; no real-API follow-up
candidate.
