# v1-messages — src/app/api/v1/messages/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/messages/` (`OPTIONS`, `POST` js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases; gate 16 pass / FAIL recording+behavior (empty cases) | PARTIAL |

Notes: OPTIONS returns a fixed CORS Response (Response objects can't cross the bridge); POST delegates to handleChat (@/sse/handlers/chat.js) — the whole chat pipeline stays JS. Route imports no next/* so record COULD run, but executing POST would drive the real chat pipeline on generated inputs — deliberately not recorded (js_only by design). Gate fails only on empty recording — inherent. `enable` no-op — safe.
