# token-refresh-providers — open-sse/services/tokenRefresh/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/tokenRefresh/` (`classifyOAuthRefreshError`, `refreshZedToken`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 223/223, gate pass | RUST_PASS |

Notes: re-recorded (stale hash); 223 cases. 17 `refresh*Token` stubs now
return `js_only` errors (network/async IO — stay JS).
