# token-refresh-providers — open-sse/services/tokenRefresh/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/tokenRefresh/` (`classifyOAuthRefreshError`, `refreshZedToken` ported; 17 `refresh*Token` + `dedupRefresh` js_only) | behavioral-spec/04-core-engine/token-refresh | local | no (pending enable) | diff 223/223 + 79 held-out, gate pass | RUST_PASS |

Notes: Directory unit = `dedup.js` (`dedupRefresh` — callback param +
module-level `Map` cache + `Date.now`, auto-js_only by bridge) and
`providers.js` (19 exports). Only two exports are pure/sync:
`classifyOAuthRefreshError` (JSON error classifier — ported with
marker-aware JS truthiness/`String()`/`||` semantics; `serde_json` parse
approximates V8 `JSON.parse`, lone-surrogate/`1e999` edge divergence
possible but held-out cases all match) and `refreshZedToken` (returns
`null`). All `refresh*Token` functions do `fetch`/`proxyAwareFetch`,
dynamic `import()`, module singletons and `AbortSignal.timeout` —
network/async IO → `js_only` per brief rules; port.rs stubs return
`Err("js_only: …")`. Sibling crate `rust/token-refresh` covers
`tokenRefresh.js` (the other half of this service area).
