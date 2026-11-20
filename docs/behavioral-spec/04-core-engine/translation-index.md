# Core Engine Part A — Translation & Streaming Index

Map of `docs/behavioral-spec/04-core-engine/` files covering 9Router's
request/response translation, SSE streaming, and tool calling. Reference:
`reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`,
`open-sse/` (the provider-agnostic engine) + `src/sse/` (app glue).

Sibling specs (other agents): `README.md`, `model-resolution.md`,
`routing.md`, `routing-index.md`, `account-selection.md`, `fallback.md`,
`retry.md`.

## This spec set

| File | Contents | Behavior IDs |
|---|---|---|
| `request-translation.md` | Format detection, translateRequest pipeline, per-format request translators (OpenAI↔Claude↔Gemini↔Responses, Vertex/Antigravity/Gemini-CLI envelopes), Claude request finalization, thinking normalization, tool-id repair, modality stripping, cloaking | RT-001…RT-012 |
| `response-translation.md` | Streaming translateResponse pipeline, per-format chunk translators, non-streaming converters, forced SSE→JSON, usage/finish-reason tables | RS-001…RS-009 |
| `streaming-sse.md` | Stream-mode decision, SSE line parsing, translate vs passthrough transform streams, SSE framing, Responses terminal semantics, disconnect/stall/cancel | SS-001…SS-009 |
| `tool-calling.md` | Tool decl/call/result matrix across formats, id pairing rules, streaming contracts, tool_choice, arg integrity, dedup/cloak/fingerprint | TC-001…TC-010 |
| `translation-field-matrix.md` | Compact field-by-field map (scalars, messages, tools, chunk shapes, finish reasons, dropped fields) | — |

## Call chain (verified)

```
src/app/api/v1/* route
 → src/sse/handlers/chat.js            (parse, combo expand, account loop — sibling specs)
 → open-sse/handlers/chatCore.js       handleChatCore
     detectFormat / detectFormatByEndpoint        (RT-001)
     providerThinking override, RTK pre-translate (cursor only)
     stream decision                                (SS-001)
     detectClientTool / isNativePassthrough        (skip translation)
     stripUnsupportedModalities + prefetchRemoteImages (RT-010)
     translateRequest                              (RT-002…RT-012)
     dedupeTools, defaultClaudeToolType, token savers (RTK/headroom/caveman/ponytail/pxpipe)
     anchorClaudeCache (claude passthrough)
     getExecutor(provider).execute()               (provider upstream call)
     401/403 → refreshWithRetry → retry once
     error → createErrorResult(status, msg)
     !clientRequestedStreaming && (forceStream || responses format)
         → handleForcedSSEToJson                   (RS-008)
     !stream → handleNonStreamingResponse          (RS-007)
     stream → handleStreamingResponse
         buildTransformStream (translate / codex / passthrough)
         pipeWithDisconnect → createSSEStream → client (SS-002…SS-007)
```

## Key invariants (must hold in Rust port)

1. **Pivot through OpenAI** unless a direct `source:target` translator is
   registered (only `claude:kiro` request-side and `kiro:claude`
   response-side today). Direct-route check happens BEFORE the two-hop.
2. **Capture-before-translate**: thinking intent and session id are
   captured from the ORIGINAL body before any conversion; thinking is
   applied AFTER translation in provider-native format.
3. **Claude finalize is last** (before cloaking): cache_control budget ≤4,
   tool_use ordering, trailing user turn, thinking placeholders,
   tool_result image hoisting for non-Anthropic providers.
4. **Tool-call ids**: `^[a-zA-Z0-9_-]+$` everywhere; missing streamed ids
   are minted per-index (`ensureStreamToolCallIds`); Gemini ids uniquified
   request-wide; Responses call_ids clamped to 64 chars.
5. **Stream termination**: `[DONE]` appended in passthrough except
   gemini-family providers; Responses passthrough synthesizes
   `response.completed`/`response.failed`; chat→responses defers
   `response.completed` until usage or 3s/DONE/flush.
6. **No silent format fallback**: unknown source→target pairs pass the
   body through unchanged (only same-format guarantee is
   filterToOpenAIFormat when target=openai).
7. **Claude cloaking** (`_ide` suffix + decoys + `_toolNameMap`) applies to
   `cloakToolsOnOAuth` providers with `sk-ant-oat` keys; decloaking happens
   on every response path including same-format passthrough.
8. **Errors mid-stream** become terminal SSE frames only (HTTP 200 already
   sent): `{error}`+`[DONE]` for OpenAI clients, `event:error` for Claude,
   `response.failed`+`[DONE]` for Responses. Stall timeout aborts upstream.

## Coverage gaps / follow-ups

- `utils/usageTracking.js` internals (`estimateUsage`, `addBufferToUsage`,
  `filterUsageForFormat`, `mergeUsage`) — PARTIAL (RS-009).
- `utils/toolDeduper.js`, `utils/opencodeFingerprint.js`,
  `utils/sessionManager.js`, `utils/claudeSignature.js`,
  `utils/claudeCloaking.js` (partial), `services/thoughtSignatureStore.js` —
  identified, not fully read.
- `transformer/responsesTransformer.js` (Codex Responses SSE transform) —
  PARTIAL (SS-009).
- Kiro/Cursor/CommandCode/Ollama translators — files exist
  (`translator/request|response/*-to-kiro.js` etc.) but were out of this
  spec's detail scope; they are additional direct/pivot routes needing
  their own pass if those providers are in migration scope.
- `src/sse/handlers/chat.js` entry glue — covered by sibling routing
  specs.
- `deepseekWebTools.js` / `webTools.js` (1033+572 lines) — web-search tool
  binding layer, not read; relevant only if web-tools providers migrate.
