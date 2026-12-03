# headroom-extras — src/app/api/headroom/extras/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/extras/` (`GET`, `POST`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 42 LOC route (`route.js`). `GET` returns install-log
tail on `?log=1` else `findPython310()` + `getInstalledHeadroomExtras`
status merged over `HEADROOM_COMPRESSION_EXTRAS`; `POST` runs
`installHeadroomExtras(requested)` (body.extras array filter);
`DELETE` runs `uninstallHeadroomExtras(requested)`. POST/DELETE map
`NOT_INSTALLED`/`NO_PYTHON`/`INVALID_EXTRAS` error codes to 400.

Evidence: `next/server` + `@/lib/headroom/{detect,process}` unimportable
under plain Node → record impossible. All 3 exports js_only; stub
port.rs; crate builds; gate fails only on "no recorded cases".
Orchestrator: keep JS — python/pip process IO.
