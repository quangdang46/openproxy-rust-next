# api-v1-search — src/app/api/v1/search/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/search/` (`OPTIONS`,`POST` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: POST delegates to handleSearch (@/sse/handlers/search.js — search pipeline, another unit). OPTIONS returns a static web `Response` with CORS headers — not JSON-serializable through the wire. Nothing portable.
