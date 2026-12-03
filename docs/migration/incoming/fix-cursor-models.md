# fix: cursor-models — open-sse/services/cursorModels.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/cursorModels.js` (`parseCursorUsableModels`, `parseCursorAvailableModels`, `mergeCursorModelFlags`, `resolveAutoModelSelection` ported; `resolveCursorModels`, `clearCursorModelCache` js_only) | — | local | no (pending enable) | diff 124/228, gate fail | PARTIAL |

## Root causes found

1. **Error class mapping missing in `index.cjs`** (real bug): the scaffold's
   wrapper called `native[name]` bare, so Rust `Err("TypeError: …")` reached
   JS as a plain `Error` — `error_type:"Error"` + prefixed message instead of
   `error_type:"TypeError"` + bare message (11 recorded cases across
   `parseCursorUsableModels`, `parseCursorAvailableModels`,
   `mergeCursorModelFlags`). Sibling crates (`cursor-checksum`,
   `cursor-protobuf`) already carry the `restoreError` prefix→Ctor remap.
   Fix: added the identical `restoreError` block and wrapped calls in
   `rust/cursor-models/index.cjs:46-57,70-76` — mirrors the production
   adapter `callRust` in `js/9router/open-sse/services/cursorModels.js:22-31`
   which does the same `TypeError:` → `TypeError` remap.

2. **Gate `panics` violations** (real bugs): `unreachable!` at
   `src/port.rs:444` (`as_dinput`) and `.unwrap()` at `:547`
   (`merge_cursor_model_flags`). Fixed: `// INFALLIBLE:` justification for
   the unreachable arm (`js_bridge::string_units` returns `Some` for every
   `Value::String`, `rust/js-bridge/src/js.rs:42-53`) and a `let-else`
   restructure for the unwrap (non-array `models` already returned early at
   `:535-537`). Rebuilt via `rust-anything build` — clean.

## Result

- `diff`: **124/228** (was 113/228). All 124 ported-export cases match,
  including the 11 error-class cases.
- Remaining 104 failures are exclusively `resolveCursorModels` (103) +
  `clearCursorModelCache` (1) → `{"missing":true}`: js_only (http2 fetch to
  Cursor AgentService, module-level `catalogCache` Map, 10s timeout — see
  `rust-anything.json` js_only reasons and `cursorModels.js:32-34,56-58`).
  Irreducible for the same reason as cursor-checksum's `buildCursorHeaders`.

## Gate status (fail)

- `api`/`behavior`: the 104 js_only cases.
- `panics`: **verified fixed** — gate now reports `pass panics ... (1
  excused by // INFALLIBLE:)`.
- `recording`: **FAIL — caused by the index.cjs fix.** `recorded-from.json`
  fingerprints the whole import graph, which includes
  `rust/cursor-models/index.cjs` (the rewired `cursorModels.js` imports it).
  Any wrapper fix invalidates the fingerprint. Remedy is `rust-anything
  record rust/cursor-models` — NOT run here because (a) the JS module already
  delegates ported fns to the Rust port, so re-recording is circular
  (pre-existing condition: the Dec-2 recording already went through
  `callRust`), and (b) `resolveCursorModels` cases may make real http2
  network calls. Orchestrator decision needed.
- `error cases`/`coverage`: pass/partial as before.

## Notes for orchestrator

- The index.cjs change is required for parity (production `callRust` already
  remaps); do not revert it to silence the fingerprint warning.
- If re-recording: use the same `--count`/`--inputs inputs.jsonl` as the
  original run and prefer `--sandbox` (no network) so `resolveCursorModels`
  cases record fast `{"ok":null}` failures instead of 10s http2 timeouts.
