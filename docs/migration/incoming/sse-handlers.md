# sse-handlers — src/sse/handlers/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/sse/handlers/` (`handleChat`, `handleEmbeddings`, `handleFetch`, `handleImageGeneration`, `handleSearch`, `handleStt`, `handleSystemone`, `handleTts`, `handleVideoCreate`, `handleVideoGet` — all js_only) | behavioral-spec — app-side request handlers | local | no (pending enable) | n/a — no crate (IO-bound unit) | BLOCKED |

Notes: 9 files / ~1693 LOC of Next.js request→response orchestration.
Every export takes a Fetch `Request`, does auth (`extractApiKey`,
`isValidApiKey`, `getKeyAccessContext`/`enforceKeyAccess`), settings/DB
reads (`getSettings`, combo expansion via `open-sse/services/combo.js`),
then delegates to the open-sse pipeline (`handleChatCore`,
`handle*Core` handlers, capacity adapter, pxpipe transforms) and returns
a streaming `Response`. Representative: `chat.js:37` `handleChat`
imports ~25 modules spanning localDb, open-sse handlers/services/utils,
pxpipe, sessionManager — pure request parsing is a small fraction and is
interleaved with awaits on DB/network.

The actual translation/routing logic lives in `open-sse/` (already
assessed: `chat-core.md`, `open-sse-handlers.md`, `open-sse-services.md`,
`translator-*.md`, `*-providers.md` fragments). These handlers are the
app-side glue the v1 routes call (see `api-chat-completions.md`,
`api-v1-embeddings.md`, `api-v1-search.md`, `api-web-fetch.md`,
`image-generations.md`, `audio-transcriptions.md`, `video-generations.md`,
`v1-systemone.md` — all marked js_only for the same reason).

No `rust/` crate exists for this unit and none is warranted: Fetch
Request/Response objects, streams, timers, and DB state cannot cross the
bridge. Recommend js_only marking; keep JS permanently (adapter layer).
