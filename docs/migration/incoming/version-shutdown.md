# version-shutdown — src/app/api/version/shutdown/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/version/shutdown/` (`POST` — js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only — IO export) | PARTIAL |

Notes: Sole export `POST` (route.js:5) calls `killAppProcesses()` (`@/lib/appUpdater`), schedules `process.exit(0)` via `setTimeout`, returns `NextResponse.json` — process IO, correctly js_only. Module unimportable under Node ESM (`next/server`), so record yields 0 cases. All other gate items pass.
