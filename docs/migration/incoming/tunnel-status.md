# tunnel-status — src/app/api/tunnel/status/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/status/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 25-LOC route (`route.js`). Sole export `GET` (:10) reads a
process-global 3s probe cache (`global.__tunnelStatusCache` :8,
`STATUS_CACHE_TTL_MS` :4) around `getTunnelStatus()`/`getTailscaleStatus()`
(`@/lib/tunnel` — live network probes) plus live `getDownloadStatus()`,
then `NextResponse.json`. Mutable module state + network IO → js_only.
Underlying probes are owned by `src/lib/tunnel/*` units. Scaffold
`rust/tunnel-status` exists unmodified. Keep JS.
