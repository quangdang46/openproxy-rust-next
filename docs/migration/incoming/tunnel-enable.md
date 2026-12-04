# tunnel-enable — src/app/api/tunnel/enable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/enable/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 21-LOC route (`route.js`). Sole export `POST` (:8) calls
`enableTunnel()` (`@/lib/tunnel`), same best-effort
`getSettings().then(configureTunnelMonitoring)` monitor restart
(:11-13), then `await`s an 8s `setTimeout` DNS-warmup delay
(`DNS_WARMUP_DELAY_MS` :6, :15) before `NextResponse.json`. Timers +
tunnel IO → js_only; the delay is a module const, not an export. Real
logic lives in `src/lib/tunnel/*` units. Scaffold `rust/tunnel-enable`
exists unmodified. Keep JS.
