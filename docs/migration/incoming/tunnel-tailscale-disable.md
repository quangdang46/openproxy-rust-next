# tunnel-tailscale-disable — src/app/api/tunnel/tailscale-disable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-disable/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 17-LOC route (`route.js`). Sole export `POST` (:6) calls
`disableTailscale()` (`@/lib/tunnel`), best-effort
`getSettings().then(configureTunnelMonitoring)` (:9-11),
`NextResponse.json`. Identical shape to `tunnel/disable`. Process IO →
js_only; real logic in `src/lib/tunnel/tailscale/` unit. Scaffold
`rust/tunnel-tailscale-disable` exists unmodified. Keep JS.
