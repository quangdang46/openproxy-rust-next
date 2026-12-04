# systemone-core — open-sse/handlers/systemoneCore.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/systemoneCore.js` (`buildSystemoneUrl` ported; `handleSystemoneCore` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 89/89 | RUST_PASS |

Notes: `rust-anything.json` unit is the real file
`open-sse/handlers/systemoneCore.js`. One export ported:
`buildSystemoneUrl(override, cfg)` (:14) — resolves the SystemOne upstream
URL from override/config. js_only: `handleSystemoneCore` (:33) — async
request handler (input validation, upstream fetch, response shaping — IO).
The JS file does not yet delegate to `rust-runtime/` — enable pending.
`src/port.rs` has no `unimplemented!`; `systemone_core.node` built.
Distinct from `open-sse/services/systemoneRouter.js` (already RUST_PASS via
its own crate) and `src/app/api/v1/systemone/` (route, js_only).
