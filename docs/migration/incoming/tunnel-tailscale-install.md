# tunnel-tailscale-install — src/app/api/tunnel/tailscale-install/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tunnel/tailscale-install/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 72-LOC route (`route.js`, `"use server"`). Sole export `POST`
(:17) resolves sudo password from body/`getCachedPassword()`/
`loadEncryptedPassword()` (`@/mitm/manager` :6), calls
`installTailscale` (`@/lib/tunnel` :5) inside a `ReadableStream` SSE
response (:36-63) with `execSync("which brew")` platform probing
(`hasBrew` :13-15), `os.platform()`, `initDbHooks` side effect at module
load (:9). Streams + child_process + encrypted-password IO → js_only;
no portable exports. No scaffold crate exists for this unit — nothing
to port. Keep JS.
