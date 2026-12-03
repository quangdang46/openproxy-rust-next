# elevenlabs-voices — src/app/api/media-providers/tts/elevenlabs/voices/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/elevenlabs/voices/` (`GET` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 0 cases; diff n/a; gate fails only `behavior` (empty cases) — all other checks pass | PARTIAL |

Notes: Next.js route handler: `getProviderConnections` DB read +
`fetchElevenLabsVoices` network call + `Intl.DisplayNames` grouping — all
IO per ADR-0003; `exports: []`, `GET` in `js_only`. `record` ran clean
(0 cases). The byLang grouping logic is pure but lives inline inside `GET`
(the only export) so it is not bridge-recordable; unverifiable anyway since
the Response records as `{}`. port.rs `get` stub returns
`Err("js_only: …")` (never reached — `index.cjs` re-exports the JS
original). Do NOT enable.
