# cli-cmd-xaiVideo — cli/src/cli/commands/xaiVideo.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/commands/xaiVideo.js` (1 of 6 exports ported) | behavioral-spec (cli area) | local | no (pending enable) | diff 12/12, gate pass | RUST_PASS |

Ported: `sanitizeText` — `String(text ?? "")` coercion + global
`/Bearer\s+[A-Za-z0-9._~+/=-]{8,}/gi` → `"Bearer [redacted]"`, implemented on
UTF-16 units (JS `\s` set, ASCII-ci `Bearer`, maximal token run).

js_only: `run`, `parseArgs` (pre-existing: prints/env), plus reclassified
`pollUntilDone` (http.request + timers + AbortSignal), `downloadToFile`
(https/http streams + fs), `imageInputToUrl` (fs.readFileSync + base64) —
added to `rust-anything.json` `js_only` by hand (the analyzer had marked
them portable; their IO cannot cross the JSON wire). `rust-anything refresh`
regenerated lib.rs/index.cjs/js.rs/wire.rs/Cargo.toml for `sanitizeText` only.

Notes:
- Re-recorded: 12 cases, all sanitizeText. No prior cases.jsonl existed.
- `#![allow(non_snake_case)]` added to lib.rs — generated crate name
  `cli_cmd_xaiVideo` trips `-D warnings`.
- Gate all pass.
