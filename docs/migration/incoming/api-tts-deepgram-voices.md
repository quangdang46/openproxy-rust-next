# api-tts-deepgram-voices — src/app/api/media-providers/tts/deepgram/voices/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/deepgram/voices/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases; diff n/a; gate fails only `behavior` (empty cases) — all other checks pass | PARTIAL |

Notes: Sole export `GET` — `getProviderConnections` DB + `fetch`
api.deepgram.com `/v1/models` + `Intl.DisplayNames` grouping. All
IO-bound, js_only; `exports: []`. `record` ran clean (0 cases). The byLang
grouping/dedup is pure but inline in the handler (not an export), so not
bridge-recordable. port.rs `get` stub returns `Err("js_only: …")` (never
reached). `cargo fmt` applied. Do NOT enable.
