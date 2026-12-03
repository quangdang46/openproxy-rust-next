# api-headroom-start — src/app/api/headroom/start/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/start/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: Sole export `POST` — getSettings DB + `startHeadroomProxy` process
spawn + error.code mapping. parsePortFromUrl is module-internal. All
IO-bound, js_only. Gate fails only on the non-empty-recording check.
