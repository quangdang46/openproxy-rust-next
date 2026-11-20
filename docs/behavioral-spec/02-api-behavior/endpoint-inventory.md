# Endpoint Inventory (9Router API compatibility layer)

All paths below are **public** paths. 9Router is a Next.js app; public
paths are produced by `rewrites()` in
`reference/9router/next.config.mjs` (lines 73–112) mapping onto route
handlers under `src/app/api/`. `proxyClientMaxBodySize` defaults to
`128mb` (`next.config.mjs:10,50`) — large base64 payloads are accepted.

## Rewrite map (`next.config.mjs:73–112`)

| Public path | Destination | Order note |
|-------------|-------------|------------|
| `/v1/v1/:path*` | `/api/v1/:path*` | first — dedupes double-prefixed clients |
| `/v1/v1` | `/api/v1` | |
| `/codex/:path*` | `/api/v1/responses` | Codex CLI shim |
| `/responses` | `/api/v1/responses` | |
| `/systemone` | `/api/v1/systemone` | |
| `/v1beta/:path*` | `/api/v1beta/:path*` | |
| `/v1beta` | `/api/v1beta` | |
| `/v1/:path*` | `/api/v1/:path*` | catch-all → inference API |
| `/v1` | `/api/v1` | → `src/app/api/v1/route.js` (re-exports `models` GET/OPTIONS) |

Note: `/v1/web/fetch` is reachable because `/v1/:path*` maps to
`/api/v1/web/fetch`. The `KIND_ENDPOINT` table in
`src/app/api/v1/models/info/route.js` calls it `/v1/fetch` — that path has
no route (MISMATCH vs actual route; informational only).

## Inference endpoints (`/v1/*`, all under `src/app/api/v1/`)

| Method | Public path | Route file | Handler |
|--------|-------------|-----------|---------|
| POST, OPTIONS | `/v1` | `src/app/api/v1/route.js` | re-exports `GET, OPTIONS` from `./models/route` |
| POST, OPTIONS | `/v1/chat/completions` | `src/app/api/v1/chat/completions/route.js` | `src/sse/handlers/chat.js::handleChat` |
| POST, OPTIONS | `/v1/messages` | `src/app/api/v1/messages/route.js` | `handleChat` (format forced to claude by `detectFormatByEndpoint`) |
| POST, OPTIONS | `/v1/messages/count_tokens` | `src/app/api/v1/messages/count_tokens/route.js` | local mock estimator (no provider call) |
| POST, OPTIONS | `/v1/responses` | `src/app/api/v1/responses/route.js` | `handleChat` (format forced `openai-responses`) |
| POST, OPTIONS | `/v1/responses/compact` | `src/app/api/v1/responses/compact/route.js` | sets `body._compact=true`, re-dispatches to `handleChat` |
| POST, OPTIONS | `/v1/api/chat` | `src/app/api/v1/api/chat/route.js` | `handleChat` then `transformToOllama` (NDJSON) |
| GET | `/v1/models` | `src/app/api/v1/models/route.js` | `buildModelsList(["llm"])` |
| GET | `/v1/models/info?id=…&kind=…` | `src/app/api/v1/models/info/route.js` | single-model metadata |
| GET | `/v1/models/{kind}` and `/v1/models/{provider}/{model}` | `src/app/api/v1/models/[...model]/route.js` | kind-filtered list or single-model lookup |
| POST, OPTIONS | `/v1/embeddings` | `src/app/api/v1/embeddings/route.js` | `src/sse/handlers/embeddings.js::handleEmbeddings` |
| POST, OPTIONS | `/v1/images/generations` | `src/app/api/v1/images/generations/route.js` | `src/sse/handlers/imageGeneration.js::handleImageGeneration` |
| POST, OPTIONS | `/v1/audio/speech` | `src/app/api/v1/audio/speech/route.js` | `src/sse/handlers/tts.js::handleTts` |
| POST, OPTIONS | `/v1/audio/transcriptions` | `src/app/api/v1/audio/transcriptions/route.js` | `src/sse/handlers/stt.js::handleStt` (`maxDuration = 300`) |
| GET, OPTIONS | `/v1/audio/voices?provider=…[&lang=…]` | `src/app/api/v1/audio/voices/route.js` | local aggregator → internal media-providers API |
| POST, OPTIONS | `/v1/search` | `src/app/api/v1/search/route.js` | `src/sse/handlers/search.js::handleSearch` |
| POST, OPTIONS | `/v1/web/fetch` | `src/app/api/v1/web/fetch/route.js` | `src/sse/handlers/fetch.js::handleFetch` |
| POST, OPTIONS | `/v1/systemone` | `src/app/api/v1/systemone/route.js` | `src/sse/handlers/systemone.js::handleSystemone` |
| POST, OPTIONS | `/v1/videos/generations` | `src/app/api/v1/videos/generations/route.js` | `handleVideoCreate(request,"generations")` |
| POST, OPTIONS | `/v1/videos/edits` | `src/app/api/v1/videos/edits/route.js` | `handleVideoCreate(request,"edits")` |
| POST, OPTIONS | `/v1/videos/extensions` | `src/app/api/v1/videos/extensions/route.js` | `handleVideoCreate(request,"extensions")` |
| GET, OPTIONS | `/v1/videos/{id}` | `src/app/api/v1/videos/[id]/route.js` | `handleVideoGet(request, id)` |

## Gemini endpoints (`/v1beta/*`)

| Method | Public path | Route file | Handler |
|--------|-------------|-----------|---------|
| GET, OPTIONS | `/v1beta/models` | `src/app/api/v1beta/models/route.js` | static `PROVIDER_MODELS` → Gemini `models[]` shape |
| POST, OPTIONS | `/v1beta/models/{provider}/{model}:{action}` and `/v1beta/models/{model}:{action}` | `src/app/api/v1beta/models/[...path]/route.js` | `:generateContent` → non-stream, `:streamGenerateContent` → SSE; TTS requests bypass to Google native |

## Health / misc public endpoints (adjacent, not `/v1`)

| Path | File | Notes |
|------|------|-------|
| `/api/health`, `/api/init`, `/api/locale` | `src/app/api/{health,init,locale}/route.js` | dashboard plumbing; see 06-dashboard-behavior |

## CORS contract (all `/v1*` routes)

Every route file exports `OPTIONS` returning `204`-style empty `Response`
with `Access-Control-Allow-Origin: *`, `Access-Control-Allow-Methods`
(`GET, POST, OPTIONS` for chat/messages/responses/v1beta; `POST, OPTIONS`
for modality endpoints; `GET, OPTIONS` for models/voices/videos-GET), and
`Access-Control-Allow-Headers: *`. Error responses also carry
`Access-Control-Allow-Origin: *` via `errorResponse`.

- Chat-family OPTIONS (chat/completions, messages, responses,
  responses/compact, api/chat, v1beta POST): methods `"GET, POST, OPTIONS"`
  — chat/completions/route.js:14–25, messages/route.js:13–24,
  responses/route.js, v1beta [...path]/route.js:32–40.
- Modality OPTIONS: methods `"POST, OPTIONS"`.
- Models GET: methods `"GET, OPTIONS"`.

## OpenProxy comparison (route surface)

OpenProxy mounts the same surface in `reference/openproxy/src/server/api/mod.rs`
(`routes()`, lines 79–310) plus extra endpoints 9Router does not have:
`/v1/images/edits`, `/v1/video/generations` (singular), `/v1/audio/music`,
`/v1/rerank`, `/v1/moderations`, `/v1/chat/search`, `/v1/v1/*` mirror routes
for nearly every `/v1/*` path, `/v1/models/{kind}` and
`/v1/models/{provider}/{model}` as real routes (9router uses a catch-all),
`/v1beta/models` + `/v1beta/models/{*path}` (`v1beta.rs:22–31`),
`/v1/api/chat` (`v1_api_chat.rs:21–25`), `/v1/messages/count_tokens`
(`compat.rs`, mounted at mod.rs:143–152). OpenProxy adds admin/dashboard
routes under `/api/*` with its own guard — dashboard parity is tracked in
06, not here.

Differences worth flagging:

- 9router `/v1` GET re-exports the models list; OpenProxy has explicit
  `/v1` GET (`v1_root`, mod.rs:87) — verify body parity separately.
- 9router has no `/v1/images/edits`, `/v1/audio/music`, `/v1/rerank`,
  `/v1/moderations`, `/v1/chat/search`, `/v1/video/generations` (singular)
  — these are OpenProxy additions (INTENTIONAL_CHANGE candidates; confirm
  with owner whether they must stay).
- OpenProxy binds `127.0.0.1:4623` by default vs 9router `0.0.0.0:20128`
  (see 01-cli-behavior).

## Verification status

VERIFIED for route files and rewrite map (all files read at pinned commit).
Dashboard `/api/*` routes beyond `/api/v1*` intentionally not enumerated.
