# pxpipe-restart — src/app/api/pxpipe/restart/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/restart/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 14 LOC route (`route.js`). `POST` calls
`unloadPxpipe()` then `await loadPxpipe()` (dynamic module reload to pick
up an upgraded install) and returns `getPxpipeStatus()`; errors → 500
`{error, code}`. Pure module-lifecycle IO, no pure surface.

Evidence: `next/server` + `@/lib/pxpipe/{loader,service}` unimportable
under plain Node → record impossible. Export js_only; stub port.rs;
crate builds; gate fails only on "no recorded cases". Orchestrator:
keep JS permanently — process module state.
