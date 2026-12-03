# pxpipe-start — src/app/api/pxpipe/start/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/start/` (`POST`) | n/a (Next.js route glue) | local | no (n/a — never enabled) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Agent-05. `bridge` scaffolded (1 export `POST`), `record` fails at
import on `next/server` (`ERR_MODULE_NOT_FOUND`). Handler is fs/process IO
glue: `getInstallInfo`, `installPxpipe`, `loadPxpipe`, `getPxpipeStatus`,
`getSettings` (DB) → `NextResponse.json`. Scaffold removed.
