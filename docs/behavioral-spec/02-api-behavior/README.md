# 02 — API Behavior (9Router compatibility layer)

Scope: every HTTP endpoint 9Router exposes that an API client can call —
the `/v1/*` OpenAI-compatible surface, `/v1/messages*` Anthropic-compatible
surface, `/v1beta/*` Gemini-compatible surface, `/v1/responses*` OpenAI
Responses surface, auxiliary `/v1/*` endpoints (search, fetch, systemone,
videos, audio, models), request validation, error mapping, HTTP status
codes/headers, and SSE behaviour at the API layer.

Dashboard/admin APIs (`/api/*` under `src/app/api/` other than `api/v1*`)
are **out of scope** here — they belong to `06-dashboard-behavior/`.
Provider/executor internals belong to `03-provider-behavior/` and
`04-core-engine/`; this directory documents only what the API layer
guarantees to clients.

## Reference pins

- 9Router: `reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`
- OpenProxy: `reference/openproxy` @ `0cc228248090350a37ebafbd33d25b46e9590bd9`

## Files

| File | Contents |
|------|----------|
| `endpoint-inventory.md` | Every route, rewrite rule, method, and handler mapping |
| `openai-compatible.md` | `/v1/chat/completions`, `/v1/embeddings`, `/v1/images/generations`, `/v1/audio/*`, `/v1/models*`, `/v1/api/chat` |
| `anthropic-compatible.md` | `/v1/messages`, `/v1/messages/count_tokens` |
| `responses-api.md` | `/v1/responses`, `/v1/responses/compact`, `/codex/*`, `/responses` rewrite |
| `gemini-compatible.md` | `/v1beta/models` list + `:generateContent`/`:streamGenerateContent` + Gemini-native TTS passthrough |
| `request-validation.md` | JSON parsing, model validation, API-key enforcement, per-key access control, bypass patterns |
| `error-handling.md` | Error body shape, status→type/code mapping, `unavailableResponse`, upstream error parsing, status catalog |
| `sse-behavior.md` | SSE headers, transform selection, stall/disconnect handling, abort terminals, forced SSE→JSON |
| `other-endpoints.md` | `/v1/search`, `/v1/web/fetch`, `/v1/systemone`, `/v1/videos/*`, `/v1/audio/voices` |

## Key architectural facts (verified)

- Next.js `rewrites()` in `next.config.mjs` map public paths onto
  `src/app/api/*` route handlers (see `endpoint-inventory.md`).
- Almost every inference endpoint funnels into
  `src/sse/handlers/chat.js::handleChat` (chat/messages/responses/v1beta),
  or a modality-specific `src/sse/handlers/*.js` wrapper that mirrors the
  same auth → validate → credential-fallback → core-handler pattern.
- The actual provider call lives in `open-sse/handlers/chatCore.js`
  (`handleChatCore`) and `open-sse/handlers/*Core.js`.
- All client-facing errors are built by `open-sse/utils/error.js`
  (`errorResponse` / `unavailableResponse` / `createErrorResult`) except a
  few endpoints that return `Response.json` directly (noted per entry).
- OpenProxy (`reference/openproxy`) implements the same surface in Rust
  under `src/server/api/`; per-endpoint comparison is inline in each file.
  A high-level divergence list lives in `reference/openproxy/docs/parity-9router.md`.

## Verification legend

Entries are marked `VERIFIED` when read directly from source at the pinned
commit; `PARTIAL` when behaviour was traced but edge cases remain; and
`UNKNOWN` where evidence was insufficient. OpenProxy comparisons cite
Rust source paths actually inspected.
