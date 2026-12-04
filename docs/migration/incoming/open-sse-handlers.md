# open-sse-handlers — open-sse/handlers/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/` (11 top-level files, 18 exports) | behavioral-spec/04-core-engine | local | no | n/a — no crate | BLOCKED |

Notes: Assessment only. NOTE: the plan's sibling unit
`open-sse/handlers/chatCore/` (the `chatCore/` SUBDIRECTORY —
`nonStreamingHandler.js`, `requestDetail.js`, `sseToJsonHandler.js`,
`streamingHandler.js`) already has crate `rust/chat-core`; that does NOT
cover this unit's `chatCore.js` file. Sub-provider dirs
(`fetch/`, `embeddingProviders/`, `imageProviders/`, `search/`,
`ttsProviders/`, `videoProviders/`) are separate plan units with their
own crates/fragments (`fetch-handler.md` etc.).

Every file here is a modality core orchestrator — async, network/stream
bound. None bridgeable as a unit; per-file triage:

| File | Exports (sample) | Verdict |
|---|---|---|
| `chatCore.js` | request orchestrator (imports executor, translator, tokenRefresh, usageDb — IO throughout) | js_only |
| `codexStt.js` | `codexHttpFetch`, `transcribeCodex` (fetch/audio IO) | js_only |
| `codexSttAudio.js` | `MAX_AUDIO_BYTES`, `MAX_AUDIO_SECONDS`, `readBounded`, `convertAudio` (stream + ffmpeg-ish IO) | js_only |
| `embeddingsCore.js` | `handleEmbeddingsCore` | js_only |
| `geminiLiveStt.js` | `transcribeGeminiLive` | js_only |
| `imageGenerationCore.js` | `handleImageGenerationCore` | js_only |
| `responsesHandler.js` | `handleResponsesCore` | js_only |
| `sttCore.js` | `handleSttCore` + re-exports | js_only |
| `systemoneCore.js` | `buildSystemoneUrl` (pure-ish), `handleSystemoneCore` | mixed — `buildSystemoneUrl` is a portable candidate only |
| `ttsCore.js` | `handleTtsCore` + re-exports | js_only |
| `videoCore.js` | `VIDEO_ACTIONS`, `getVideoConfig`, `sanitizeSecrets` (pure helpers), `handleVideoProxyCore` | mixed — the 3 helpers are portable candidates; proxy handler is IO |

Follow-up candidates if wanted: per-file bridges for
`systemoneCore.js`/`videoCore.js` pure helpers. Otherwise unit stays JS.
