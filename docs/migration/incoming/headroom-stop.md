# headroom-stop — src/app/api/headroom/stop/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/stop/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: Sole export `POST` (route.js:6) calls `stopHeadroomProxy()` (child_process/fs, src/lib/headroom/process.js:112) and returns `NextResponse.json` — IO/Response-bound, js_only. No pure surface. Crate scaffolded, builds clean, clippy/fmt clean. `record` cannot import the module: `next/server` is unresolvable under plain Node (verified: ERR_MODULE_NOT_FOUND), so 0 cases can ever be recorded — this unit should stay JS permanently unless the Next route layer is replaced.
