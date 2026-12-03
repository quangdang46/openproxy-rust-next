# public — public/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `public/` (`public/sw.js`, 21 LOC, 0 exports, 0 bridgeable) | n/a | n/a | n/a | n/a | not-applicable |

Notes: Assigned to agent-17; no port performed. `public/sw.js` is a
browser service worker (push-notification handler) — a static asset served
to clients, not backend business logic. Plan entry: 0 exports, 0
bridgeable, wave 0, readiness 100, no risks, no internal deps. There is
nothing to port to Rust; the file must remain JS to execute in the
service-worker context. No crate created. Orchestrator: no `enable` step
needed; unit can be considered done for migration purposes.
