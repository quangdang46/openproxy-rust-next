# minimax-tts-voices — src/app/api/media-providers/tts/minimax/voices/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/minimax/voices/` (`GET` — js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases; diff n/a; gate fails only `behavior` (empty cases) — all other checks pass | PARTIAL |

Notes: Sole export `GET` (route.js:65) reads `getProviderConnections` (DB),
POSTs to the MiniMax `get_voice` endpoint, parses `base_resp`, returns
`NextResponse.json` — IO, correctly js_only; `exports: []`, port.rs has no
stubs. `record` ran clean (0 cases — module imports fine under Node ESM,
`next/server` resolves). Portable pure helpers exist but are
module-private (not exported, so not bridge-recordable): `inferLanguage`
(route.js:16), `addVoice` (:22), `normalizeMiniMaxVoices` (:28 — groups by
language, dedups by id, sorts `Custom` last then `localeCompare`).
Candidate for a real-API follow-up like `normalize_minimax_voices(data) ->
{languages, byLang}`. `enable` must NOT be run — nothing to switch on.
