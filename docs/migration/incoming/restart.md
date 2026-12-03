# restart — src/app/api/headroom/restart/route.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/restart/route.js` (sole export `POST` js_only) | behavioral-spec (api-headroom area) | local | no (pending enable) | n/a | PARTIAL |

Notes: `POST` is a Next.js route handler — `getSettings` + `restartHeadroomProxy`
process IO; correctly js_only. `port.rs` keeps stubs. Crate `rust/restart`.
Distinct from `rust/pxpipe-restart` (see pxpipe-restart.md).
