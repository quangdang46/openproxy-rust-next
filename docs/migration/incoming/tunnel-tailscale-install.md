# tunnel-tailscale-install — src/app/api/tunnel/tailscale-install/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-install/` (0 ported; `POST` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 72-LOC route (`route.js`, `"use server"`). Sole export `POST`
(:17) resolves sudo password from body/`getCachedPassword()`/
`loadEncryptedPassword()` (`@/mitm/manager` :6), calls
`installTailscale` (`@/lib/tunnel` :5) inside a `ReadableStream` SSE
response (:36-63) with `execSync("which brew")` platform probing
(`hasBrew` :13-15), `os.platform()`, `initDbHooks` side effect at module
load (:9). Streams + child_process + encrypted-password IO → js_only;
no portable exports. Scaffold `rust/tunnel-tailscale-install` exists (bridged later); port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
