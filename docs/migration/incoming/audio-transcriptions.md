# audio-transcriptions — src/app/api/v1/audio/transcriptions/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/audio/transcriptions/` (`OPTIONS`, `POST` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 13 cases (all `Response` → `{}` on the wire); diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Assigned to agent-11. 16-LOC route
(`src/app/api/v1/audio/transcriptions/route.js`): `OPTIONS` (line 6)
returns a CORS `Response`; `POST` (line 17) is a one-line delegation to
`handleStt` (`src/sse/handlers/stt.js`) — STT provider dispatch, multipart
audio parsing and response streaming, all IO-bound. Recorded cases all
observed `{}` (Response serialization) — no portable surface. All exports
`js_only`; crate builds clean, all gate checks pass except
`recording`/`behavior` (empty cases.jsonl by design). `port::{options,post}`
are `Err` stubs; `enable` must rewire to JS originals. The real logic lives
in the `src/sse/handlers/stt` unit, not here.
