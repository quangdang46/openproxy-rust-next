# api-pxpipe-stop — src/app/api/pxpipe/stop/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/stop/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: Sole export `POST` — unloadPxpipe/getPxpipeStatus in-process module
state. All IO-bound, js_only. Gate fails only on the non-empty-recording
check; nothing portable exists.
