# 04 — Core Engine (Part A): Format Translation, Streaming, Tool Calling

Scope: the highest-risk area of the 9Router backend — the provider-agnostic
translation/streaming engine under `open-sse/`, as exercised by the chat path
(`/v1/chat/completions`, `/v1/messages`, `/v1/responses`).

Reference: 9Router pinned commit `1855aa44473e88feac9d3f131b9c0c5fc9706b68`
(`reference/9router`). All `open-sse/...` paths below are relative to that repo
root. OpenProxy comparison targets `reference/openproxy` pinned commit
`0cc228248090350a37ebafbd33d25b46e9590bd9` (Rust port under `src/core/`).

## Files

| File | Contents |
|------|----------|
| [pipeline-overview.md](pipeline-overview.md) | End-to-end request/response call chain: routes → `handleChat` → `handleChatCore` → executor → SSE out. Format detection, passthrough, pre/post-translate hooks. |
| [request-translation.md](request-translation.md) | `translateRequest` pipeline: registry, direct vs pivot routes, per-pair request mappings (OpenAI ↔ Claude ↔ Gemini ↔ Responses API and secondary formats), thinking normalization, Claude cache/cloaking preparation. |
| [translation-field-matrix.md](translation-field-matrix.md) | Field-by-field mapping tables for every source→target pair. |
| [response-translation.md](response-translation.md) | `translateResponse` pipeline: per-pair streaming chunk conversion (Claude/Gemini/Responses → OpenAI hub → client format), non-streaming response translation, usage conversion, finish-reason mapping. |
| [streaming-sse.md](streaming-sse.md) | SSE machinery: `createSSEStream` translate/passthrough modes, framing (`formatSSE`), `[DONE]` handling, mid-stream error events, stall watchdog, disconnect/cancellation, usage estimation/injection, empty-stream failover. |
| [tool-calling.md](tool-calling.md) | Tool calls end-to-end: id sanitization, missing-response repair, tool_choice mapping, cloaking/decloak, Gemini thought signatures, Responses `custom_tool_call`, tool dedup, RTK compression interaction. |

## Status summary

| Area | Status |
|------|--------|
| Request/response translator registry & pivot algorithm | VERIFIED |
| OpenAI↔Claude request mapping | VERIFIED |
| OpenAI↔Gemini request mapping | VERIFIED |
| Responses API ↔ Chat mapping | VERIFIED |
| Streaming SSE pipeline (translate + passthrough) | VERIFIED |
| Non-streaming response translation | VERIFIED |
| Tool calling lifecycle | VERIFIED |
| Thinking/reasoning normalization | VERIFIED |
| Claude cache_control re-anchoring & cloaking | VERIFIED |
| Provider-specific executors (kiro/cursor/commandcode binary/NDJSON formats) | PARTIAL (documented at interface level only; internals out of scope) |
| Combo/fusion orchestration | Out of scope here (see `05`/`06` docs when written) |

## Key architectural facts (verified)

1. **OpenAI Chat Completions is the pivot format.** Every non-OpenAI source
   translates `source → openai` then `openai → target`. A translator registered
   for the exact `source:target` pair runs as a *direct route* and skips the
   lossy double hop (`open-sse/translator/index.js:106-132`).
2. **Translators self-register** via `register(from, to, reqFn, resFn)` as
   import side effects; `translator/index.js:322-343` statically imports every
   translator module.
3. **State is per-stream and mutable.** `initState(sourceFormat)` builds the
   translator state machine (`translator/index.js:259-314`); the same `state`
   object threads through every `translateResponse` call for a stream.
4. **Request body is mutated in place** by most translators and by RTK/token
   savers; several helpers copy-on-write where noted.
5. **Two SSE modes** exist: `TRANSLATE` (parse upstream chunks →
   `translateResponse` → `formatSSE` to client format) and `PASSTHROUGH`
   (normalize/forward upstream SSE with field fixes) — see
   `open-sse/utils/stream.js`.
6. **Streaming is the default upstream path.** `stream = body.stream !== false`
   unless the provider forces non-stream or the model is image-gen
   (`chatCore.js:144-168`); providers with `forceStream` stream upstream even
   for JSON clients and the SSE is folded back via `handleForcedSSEToJson`.
7. **Format detection is heuristic**, not endpoint-only:
   `detectFormatByEndpoint` pins `/v1/responses`→openai-responses and
   `/v1/messages`→claude (`translator/formats.js:22-35`), otherwise
   `detectFormat(body)` inspects body shape (`services/provider.js:35-112`).

## OpenProxy (Rust) comparison summary

OpenProxy already ports this engine: `src/core/translator/{request,response,registry.rs}`
(~23.5k lines), `src/core/chat/mod.rs` (request plan), `src/core/executor/*`.
Notable structural differences found:

- Rust uses a `Format` enum + `TranslationRegistry` HashMap keyed by
  `(Format, Format)` instead of JS string keys; `detect_source_format`
  (registry.rs:251-333) mirrors `detectFormat` order including the
  `/v1/chat/completions`+`input[]`→openai Cursor special case
  (`detect_source_format_by_endpoint_with_body`, registry.rs:342-361).
- Rust `Format::needs_image_prefetch` (registry.rs:93-104) hardcodes the
  base64-required target set; JS derives it from `TARGETS_NEED_BASE64`
  in `translator/concerns/prefetch.js:8-12`.
- Rust VALID_OPENAI_CONTENT_TYPES includes `"refusal"` which the JS list
  (`schema/blocks.js:51-53`) does **not** — potential divergence to verify.
- OpenProxy `docs/parity-9router.md` documents intentional divergences
  (SSRF checks, fail-loud credentials) and a per-area parity audit vs
  9router v0.5.55.

## Verification legend

`VERIFIED` = read in pinned source and cross-checked against tests/docs.
`PARTIAL` = core behavior read; edge branches not exhaustively traced.
`UNKNOWN` = not verified in source.

## Unresolved questions (global)

- Q1: Exact upstream SSE event vocabularies per provider executor are only
  partially inventoried here; binary formats (kiro EventStream, cursor
  protobuf, commandcode NDJSON) are handled inside executors and are out of
  scope for this spec.
- Q2: `webTools.js` / `deepseekWebTools.js` (~1.6k lines) implement provider
  web-search tool injection; not yet fully traced.
- Q3: `rtk/` token-saver compressors alter `tool_result` content in place;
  their per-tool filters are out of scope but interact with tool-calling
  semantics (see tool-calling.md §RTK interaction).
- Q4: Whether OpenProxy Rust port currently reproduces every quirk listed
  here (cache re-anchoring, cloaking, signature defaults) needs per-module
  parity verification; parity doc claims coverage but each spec entry's
  "OpenProxy comparison" field is based on structural inspection only.
</content>
</invoke>
