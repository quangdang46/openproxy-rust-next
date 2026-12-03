# audio-voices — src/app/api/v1/audio/voices/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/audio/voices/` (`GET`,`OPTIONS` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: GET fetches upstream voices API or calls `listTtsVoices()` (network/service IO), builds OpenAI-style list inside `Response.json` + CORS; OPTIONS returns bare CORS `Response`. Response objects don't cross the JSON boundary — stays-JS. Crate is a documented js_only stub; builds clean. `enable` must NOT be run — nothing to switch on.
