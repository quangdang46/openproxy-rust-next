# version-route — src/app/api/version/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/version/` (`GET` js_only; `compareVersions` helper ported, not an original export) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: GET does `https.get` to registry.npmjs.org + mutable `global.__npmVersionCache` + `Response.json` → js_only. `compareVersions` (route.js:33) ported as extra native export `compareVersions`; verified by reading only (not exported → unrecordable). Gate: all checks pass except recording/behavior which are structurally unsatisfiable (0 recordable cases). `enable` must NOT be run — `exports` is empty (helpers are extra native exports, not original module API).
