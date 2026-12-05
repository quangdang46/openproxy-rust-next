# tunnel-tailscale-disable — src/app/api/tunnel/tailscale-disable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-disable/` (0 ported; `POST` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 17-LOC route (`route.js`). Sole export `POST` (:6) calls
`disableTailscale()` (`@/lib/tunnel`), best-effort
`getSettings().then(configureTunnelMonitoring)` (:9-11),
`NextResponse.json`. Identical shape to `tunnel/disable`. Process IO →
js_only; real logic in `src/lib/tunnel/tailscale/` unit. Scaffold `rust/tunnel-tailscale-disable`: port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
