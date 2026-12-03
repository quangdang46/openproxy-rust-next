# tts-providers — open-sse/handlers/ttsProviders/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/ttsProviders/` (`parseModelVoice`, `getTtsAdapter`, `fetchGeminiVoices`) | none | local | no (pending enable) | diff 292/292, gate pass | PARTIAL |

Notes: Ported the pure surface: `parseModelVoice` (_base.js:30 — full
JS semantics incl. UTF-16 slice, array `lastIndexOf`/`slice` element
paths, knownModels `.map/.filter/.sort` and all V8 TypeError paths),
`getTtsAdapter` (index.js:29 — SPECIAL_ADAPTERS lookup incl.
Object.prototype chain → `$function` markers, `__proto__` → `{}`), and
`fetchGeminiVoices` (gemini.js:126 — pure PREBUILT_VOICES map despite
the name). js_only: `responseToBase64`, `throwUpstreamError`,
`fetchEdgeTtsVoices`, `fetchElevenLabsVoices`, `fetchLocalDeviceVoices`,
`synthesizeViaConfig` (dynamic import + dispatch), `synthesizeMiMo` —
all need fetch/Response/process/host state. Adapter method bodies stay
JS (they are the js_only synthesize impls). `defaultModel`/
`defaultVoice` are `Option<String>`: explicit `null` collapses to the
`""` default (JS would keep `null`) — unrecorded edge, noted.
292 cases incl. authored inputs for all 10 adapter keys + proto members.
