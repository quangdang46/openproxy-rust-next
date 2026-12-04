# tunnel-tailscale-enable — src/app/api/tunnel/tailscale-enable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-enable/` (0 ported; `POST` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 17-LOC route (`route.js`). Sole export `POST` (:6) calls
`enableTailscale()` (`@/lib/tunnel`), best-effort monitor restart
(:9-11), `NextResponse.json`. Identical shape to `tunnel/enable`
(minus the 8s DNS delay). Process IO → js_only; real logic in
`src/lib/tunnel/tailscale/` unit. Scaffold `rust/tunnel-tailscale-enable`: port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
