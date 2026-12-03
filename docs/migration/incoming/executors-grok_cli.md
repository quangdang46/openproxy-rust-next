# executors-grok_cli — open-sse/executors/grok-cli.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/grok-cli.js` (`countGrokCliUserTurns`, `normalizeGrokCliEffort`, `normalizeGrokCliInput`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 56/56, gate pass | RUST_PASS |

Notes: 56 curated cases via custom `record-hooks.mjs` +
`record-register.mjs` + `curated-inputs.jsonl` in the crate dir (grok-cli
session/message shapes not reachable by the default generator).
Ported: `countGrokCliUserTurns` (17), `normalizeGrokCliEffort` (19),
`normalizeGrokCliInput` (20). js_only: `GrokCliExecutor`,
`resolveGrokCliTurnIdx`, `_getGrokCliTurnStoreSize`,
`resolveGrokCliSessionId`, `_resetGrokCliTurnStore` — module-level
`Map`/`WeakMap` turn stores, `Date.now()` + `MEMORY_CONFIG` TTL,
`sessionManager` delegation. Small, `enable`-safe for the three exports.
