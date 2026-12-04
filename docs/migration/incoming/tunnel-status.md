# tunnel-status — src/app/api/tunnel/status/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/status/` (0 ported; `GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 25-LOC route (`route.js`). Sole export `GET` (:10) reads a
process-global 3s probe cache (`global.__tunnelStatusCache` :8,
`STATUS_CACHE_TTL_MS` :4) around `getTunnelStatus()`/`getTailscaleStatus()`
(`@/lib/tunnel` — live network probes) plus live `getDownloadStatus()`,
then `NextResponse.json`. Mutable module state + network IO → js_only.
Underlying probes are owned by `src/lib/tunnel/*` units. Scaffold `rust/tunnel-status`: port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
