# qoder-context-tier — open-sse/shared/qoder/contextTier.js (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/contextTier.js` (4 of 5 exports; `applyQoderContextTier` js_only) | behavioral-spec — qoder area | local | yes (already enabled) | diff 239/239 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md). `applyQoderContextTier` stays js_only (mutates the
payload in place; object identity cannot cross the JSON wire).
Re-recorded 239 cases (1 threw), diff 239/239.
