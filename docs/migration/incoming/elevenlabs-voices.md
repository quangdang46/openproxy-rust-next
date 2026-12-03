# elevenlabs-voices — src/app/api/media-providers/tts/elevenlabs/voices/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/elevenlabs/voices/` (`GET` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: Next.js route handler: getProviderConnections DB read + fetchElevenLabsVoices network + Intl.DisplayNames grouping — all IO per ADR-0003. The byLang grouping logic is pure but lives inside GET (only export) and is unverifiable anyway since the Response records as {}. exports:[], GET js_only; gate fails only on empty recording. Do NOT enable.
