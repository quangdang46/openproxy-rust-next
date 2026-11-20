# Responses API stream helpers (`open-sse/utils/responsesStreamHelpers.js`)

Status: **RUST_PASS** (partial) — `rust/responses-stream-helpers` crate.

## Contract

- `getOpenAIResponsesEventName(eventName, chunk)` — ported: truthy
  `eventName` returned as-is; else `chunk.type` when it is a string;
  else `null`. Falsy chunks short-circuit; primitive chunks box to
  `undefined .type`.
- `isOpenAIResponsesTerminalEvent(eventName, chunk)` — ported: terminal set
  `{response.completed, response.done, response.failed, error}` (SameValueZero
  on the resolved name) OR `chunk?.response?.status` in
  `{completed, failed}`. Optional chaining on primitives yields undefined.
- Stays JS (`js_only`): `buildAbortedResponsesTerminalBytes` (TextEncoder),
  `formatIncompleteOpenAIResponsesStreamFailure` (formatSSE + `Date.now()`
  `resp_` id). The terminal-event `Set` moved into the Rust port.

## Verification

- Recorded diff: 176/176 ported cases (2 js_only exports unbound by design).
- `cargo fmt`/`clippy -D warnings`/`cargo test` clean (3/3).
- `responses-abort-terminal.test.js` 6/6 pass; manual smoke covers
  eventName passthrough, chunk.type fallback, status fallback, primitives.
