# cowork-mcp-registry — src/app/api/cli-tools/cowork-mcp-registry/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/cowork-mcp-registry/` (`GET` js_only; `isDirectConnect` helper ported, not an original export) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: GET paginates `api.anthropic.com/mcp-registry` via fetch + mutable `globalThis` 1h cache → js_only. Pure `isDirectConnect` (route.js:16, 4 regex filters) ported as extra native export; added `regex = "1"` dep; verified by reading only. `"use server"` module — record cannot import it anyway. `enable` must NOT be run — `exports` is empty (helpers are extra native exports, not original module API).
