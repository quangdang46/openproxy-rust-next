# claude-to-kiro-request — open-sse/translator/request/claude-to-kiro.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/claude-to-kiro.js` (`claudeToKiroRequest`) | behavioral-spec/04-core-engine/claude-to-kiro-request | local | yes | diff 253/253; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/claude-to-kiro-request/oracle.mjs`
— a staged copy of the DIRECT `claude:kiro` route translator (NOT reached
through the claude→openai→kiro pivot). The oracle imports the real
`open-sse/utils/kiroSessionReplay.js` + `sessionManager.js` helpers and
inlines the kiroConstants subset. `src/port.rs` is the real port; the JS
module delegates to `rust-runtime/` with `.claude-to-kiro.orig.js` kept as
fallback. Contract: `(model, body, stream, credentials)` + staged
`entropy{now}` -> result (`stream` unused). No `js_only` exports.
`register()` stays JS. NOTE: record/diff/gate need
`RUST_ANYTHING_NOW_MS`/`RUST_ANYTHING_SEED` exported (rust-anything 2.1.0
lacks `--pin-clock`; 4 no-session cases embed `generateBinaryStyleId`) —
see module-status.md row for details.
