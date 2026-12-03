# pxpipe-health — src/app/api/pxpipe/health/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/health/` (`POST`,`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: POST awaits `runHealthCheck()` (`@/lib/pxpipe/service.js` — service network probes) and returns `NextResponse.json`; `GET` is `export const GET = POST`. Zero portable surface — stays-JS. Crate is a documented js_only stub; builds clean, clippy/fmt clean. `enable` must NOT be run — nothing to switch on.
