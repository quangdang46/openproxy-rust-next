# tunnel-shared — src/lib/tunnel/shared/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/tunnel/shared/` (all 7 exports js_only) | behavioral-spec — tunnel area | local | no (pending enable) | n/a | PARTIAL |

Notes: `resolveDns` (dns.promises.Resolver), `checkInternet` (net.Socket), `loadState`/`saveState`/`clearState`/`ensureTunnelDir` (fs under DATA_DIR/tunnel), `generateShortId` (Math.random, nondeterministic) — all IO/env/nondet, correctly js_only. `watchdogConfig.js` exports only constants + `VIRTUAL_IFACE_REGEX` (no functions). Crate `rust/shared`, `.node` built.
