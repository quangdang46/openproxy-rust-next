# api-audio-speech — src/app/api/v1/audio/speech/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/audio/speech/` (`OPTIONS`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 13 cases (OPTIONS 1, POST 12, 0 threw) but all js_only; gate not runnable — diff fails on stub | BLOCKED |

Notes: Assigned to agent-12. 14-LOC route
(`src/app/api/v1/audio/speech/route.js`). `OPTIONS` (route.js:3)
returns fixed-header `Response` (platform object). `POST`
(route.js:13) is a one-line delegate to `handleTts` from
`@/sse/handlers/tts.js` — request parsing, provider routing,
upstream TTS fetch, audio response: all IO, js_only; nothing pure
is exported.

Unlike the `next/server` units, this module IS importable under
plain Node (its handler chain does not hit the `node-machine-id`
ESM bug), so `record` produced 13 cases — but every recorded
return is a `Response` serialized to `{}`, and the real POST does
provider IO, so the exports stay js_only and no honest port exists.
A stub returning `{}` would be fake coverage. Scaffold crate
removed; no coverage faked.
Orchestrator: portable logic is `handleTts` in
`src/sse/handlers/tts.js` — check which plan unit owns it; keep this
route in JS.
