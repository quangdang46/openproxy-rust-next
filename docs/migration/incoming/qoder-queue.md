# qoder-queue — open-sse/shared/qoder/queue.js (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/queue.js` (4 of 6 exports ported; `qoderQueueMaxWaitMs`, `qoderQueueStatusUrl` js_only) | behavioral-spec — qoder area | local | yes (already enabled) | diff 135/135 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md). `unimplemented!()` hits in port.rs are
doc-comment text only. js_only exports read `process.env` /
construct URLs — unchanged. Re-recorded 135 cases (9 threw),
diff 135/135. `computeQoderQueueDelayMs` uses `read_dyn` so `null`
still throws where the source does (module-status.md note).
Fragment previously missing; module-status.md is the tracking row.
