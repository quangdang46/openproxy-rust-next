# headroom-restart — src/app/api/headroom/restart/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/restart/` (`POST` js_only) | behavioral-spec — headroom area | local | no (pending enable) | n/a | PARTIAL |

Notes: Single POST: `getSettings` + `restartHeadroomProxy` (spawns headroom proxy process) + `isLoopbackHeadroomUrl` — process/env IO, correctly js_only. `parsePortFromUrl` is private. Note sibling unit `src/app/api/headroom/stop/` already has crate `rust/headroom-stop` (also js_only). Crate `rust/restart`, `.node` built.
