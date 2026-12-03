# api-pxpipe-logs — src/app/api/pxpipe/logs/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/logs/` (`GET` js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: Single GET reads pxpipe install log tail + events file (fs via @/lib/pxpipe) and parses `limit` query param (Math.min(Number||100, 500)). File IO; nothing portable.
