# tunnel-disable — src/app/api/tunnel/disable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/disable/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 17-LOC route (`route.js`). Sole export `POST` (:6) calls
`disableTunnel()` (`@/lib/tunnel` — Cloudflare tunnel teardown, see
`src/lib/tunnel/cloudflare/` unit), fires a best-effort
`getSettings().then(configureTunnelMonitoring)` side effect (:9-11),
returns `NextResponse.json`. Process/network/DB IO → js_only. The real
tunnel logic is owned by `src/lib/tunnel/*` units (see
`tunnel-cloudflare.md`, `tunnel-shared.md`, `tailscale.md`), not this
route. Scaffold `rust/tunnel-disable` exists unmodified. Keep JS.
