# api-v1-api-chat — src/app/api/v1/api/chat/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/api/chat/` (`OPTIONS`,`POST` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: POST runs the full chat pipeline (initTranslators once via module-level `initialized` flag, request.clone().json() for model sniffing, handleChat, transformToOllama). OPTIONS returns a static web `Response` with CORS headers — a Response object the JSON wire cannot carry, and it shares the module with the IO POST anyway. Nothing portable.
