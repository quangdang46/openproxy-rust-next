# version-update — src/app/api/version/update/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/version/update/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 21-LOC route (`route.js`). Sole export `POST` (:4) is the
self-update trigger: 403 unless `NODE_ENV === "production"` (:5-10),
`await killAppProcesses()` (`@/lib/appUpdater` :2 — kills sibling
cloudflared/MITM/next-server processes to release Windows file locks,
comment :13), then `spawnUpdaterAndExit()` (:18) and
`NextResponse.json`. Process spawn/kill/env IO → js_only; zero
portable surface. Sibling of `version/shutdown` (already assessed —
see `version-shutdown.md`). No scaffold crate exists for this unit —
nothing to port. Keep JS.
