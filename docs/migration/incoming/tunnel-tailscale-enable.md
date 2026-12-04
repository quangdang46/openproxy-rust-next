# tunnel-tailscale-enable — src/app/api/tunnel/tailscale-enable/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-enable/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 17-LOC route (`route.js`). Sole export `POST` (:6) calls
`enableTailscale()` (`@/lib/tunnel`), best-effort monitor restart
(:9-11), `NextResponse.json`. Identical shape to `tunnel/enable`
(minus the 8s DNS delay). Process IO → js_only; real logic in
`src/lib/tunnel/tailscale/` unit. Scaffold
`rust/tunnel-tailscale-enable` exists unmodified. Keep JS.
