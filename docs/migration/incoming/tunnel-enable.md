# tunnel-enable — src/app/api/tunnel/enable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/enable/` (0 ported; `POST` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 21-LOC route (`route.js`). Sole export `POST` (:8) calls
`enableTunnel()` (`@/lib/tunnel`), same best-effort
`getSettings().then(configureTunnelMonitoring)` monitor restart
(:11-13), then `await`s an 8s `setTimeout` DNS-warmup delay
(`DNS_WARMUP_DELAY_MS` :6, :15) before `NextResponse.json`. Timers +
tunnel IO → js_only; the delay is a module const, not an export. Real
logic lives in `src/lib/tunnel/*` units. Scaffold `rust/tunnel-enable`: port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
