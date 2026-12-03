# mitm — src/mitm/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/mitm/` (`applyAntigravityIdeVersionOverride`, `rewriteAntigravityUserAgent`, `getToolForHost`, `isChatRequest`, `extractModel`, `quotePs`) | behavioral-spec | local | no (pending enable) | diff 502/502, gate pass | RUST_PASS |

Notes: re-recorded (stale hash); 502 cases, 207 threw. Pure request-rewriting
helpers — `enable`-safe for these exports.
