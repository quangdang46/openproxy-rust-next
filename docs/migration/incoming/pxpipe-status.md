# pxpipe-status — src/app/api/pxpipe/status/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/status/` (`GET` — js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only — IO export) | PARTIAL |

Notes: Sole export `GET` (route.js:7) awaits `getSettings()` + `getPxpipeStatus()` (`@/lib/pxpipe/service.js`) and spreads the result into `NextResponse.json` — IO, correctly js_only. Module unimportable under Node ESM (`next/server`). All other gate items pass.
