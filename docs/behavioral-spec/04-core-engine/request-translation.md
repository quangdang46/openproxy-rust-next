# Request Translation — 9Router Core Engine (Part A)

Scope: how inbound client requests are converted between wire formats before
dispatch to a provider executor. Reference: `reference/9router` @
`1855aa44473e88feac9d3f131b9c0c5fc9706b68`, all paths under `open-sse/`.

The pipeline is documented end-to-end in `translation-index.md`. This file
covers the **request side**: format detection, the translate pipeline
(`translator/index.js`), per-format request translators, Claude request
finalization, thinking normalization, tool-call ID repair, modality stripping,
and tool-name cloaking.

---

## RT-001 — Format detection (endpoint + body)

- **Behavior ID:** RT-001
- **Description:** Determine the client wire format (`sourceFormat`) from the
  request endpoint path and body shape, before any translation.
- **Source:** `open-sse/translator/formats.js:22-35` (`detectFormatByEndpoint`),
  `open-sse/services/provider.js:35-112` (`detectFormat`).
- **Trigger:** Every chat request in `handleChatCore`
  (`open-sse/handlers/chatCore.js:77`).
- **Inputs:** `pathname` (URL path), `body` (parsed JSON).
- **Processing:**
  1. Endpoint wins first: `/v1/responses` → `openai-responses`;
     `/v1/messages` → `claude`; `/v1/chat/completions` with `body.input[]` →
     `openai` (Cursor CLI sends a Responses-shaped body via the chat endpoint).
  2. Body heuristics (`detectFormat`): `input` array/string without `messages`
     → `openai-responses`; `request.contents` + `userAgent === "antigravity"`
     → `antigravity`; `contents` array → `gemini`.
  3. OpenAI-specific fields (`stream_options`, `response_format`, `logprobs`,
     `top_logprobs`, `n`, `presence_penalty`, `frequency_penalty`, `logit_bias`,
     `user`) → `openai`.
  4. Claude indicators: `body.system` or `body.anthropic_version`, or
     content blocks of type `image` with `source.type === "base64"` /
     `tool_use` / `tool_result` → `claude`.
  5. Default → `openai`.
- **Outputs:** One of `FORMATS` enum
  (`open-sse/translator/formats.js:2-16`): `openai`, `openai-responses`,
  `openai-response`, `claude`, `gemini`, `gemini-cli`, `vertex`,
  `codex`, `antigravity`, `kiro`, `cursor`, `ollama`, `commandcode`.
- **Side effects:** None (pure detection).
- **Dependencies:** `FORMATS` constants; `chatCore` may pass
  `sourceFormatOverride` (e.g. `/v1/responses` route).
- **Error cases:** Malformed body → falls through to `openai` default.
- **Edge cases:** Cursor CLI Responses body on `/v1/chat/completions` is
  deliberately classified `openai`, not `openai-responses`
  (`formats.js:30-31`).
- **Test evidence:** `tests/unit/` contains detection-adjacent tests; no
  dedicated golden for `detectFormatByEndpoint` observed — **PARTIAL**.
- **OpenProxy comparison:** `src/core/translator/registry.rs` defines the same
  `Format` enum (`registry.rs:31-51`); format detection lives in the chat
  pipeline (`src/core/chat/`).
- **Rust migration requirements:** Implement endpoint-first detection, then
  body heuristics in the same order; the OpenAI-indicator check must precede
  Claude checks (ordering is load-bearing).
- **Verification status:** VERIFIED (read in full).
- **Unresolved questions:** Whether `src/sse/handlers/chat.js` pre-detects
  format for combo expansion separately from `handleChatCore` (chat.js was not
  fully read).

---

## RT-002 — translateRequest pipeline (pivot through OpenAI)

- **Behavior ID:** RT-002
- **Description:** Convert a client body from `sourceFormat` to
  `targetFormat`, pivoting through the OpenAI chat-completions shape unless a
  direct `source:target` translator is registered.
- **Source:** `open-sse/translator/index.js:69-181` (`translateRequest`).
- **Trigger:** `chatCore.js:217` calls it for every non-passthrough request.
- **Inputs:** `sourceFormat`, `targetFormat`, `model` (upstream id),
  `body` (mutated in place in several steps), `stream`, `credentials`,
  `provider`, `reqLogger`, `stripList`, `connectionId`, `clientTool`.
- **Processing order (load-bearing):**
  1. `detectClientLastRole(body)` — records the client conversation's real
     last role (`index.js:60-66`) for later trailing-user-turn repair.
  2. `stripContentTypes(result, stripList)` — removes `image_url`/`image`
     parts when `strip` includes `image`; `audio_url`/`input_audio` when
     `audio`; emptied `content` arrays become `""` (`index.js:38-52`).
  3. `normalizeThinkingConfig(result)` — deletes `body.thinking` when the last
     message is not user and not `role:"tool"`
     (`services/provider.js:171-177`).
  4. `ensureToolCallIds(result)` — sanitizes/regenerates tool-call ids to
     `^[a-zA-Z0-9_-]+$`, defaults `type:"function"`, stringifies
     `function.arguments` (`concerns/toolCall.js:27-74`).
  5. `fixMissingToolResponses(result)` — inserts `role:"tool"` messages with
     empty `content` after an assistant turn whose tool_calls lack immediate
     responses (`concerns/toolCall.js:123-154`). **Skipped when
     `targetFormat === "kiro"`** (`index.js:88-90`).
  6. `captureThinking(result)` — snapshots unified thinking intent from the
     ORIGINAL body before conversion (`concerns/thinkingUnified.js:109-114`).
  7. `captureSessionId(result, credentials, connectionId, targetFormat)` —
     stashes `credentials._clientSessionId` for Gemini/Antigravity envelopes
     (`index.js:97-99`).
  8. If `sourceFormat !== targetFormat`:
     - Direct route: `requestRegistry.get("source:target")` wins over pivot.
     - Else `source→openai` then `openai→target` via registry.
  9. `applyThinking(targetFormat, model, result, provider, thinkingIntent)` —
     unless target is `kiro` and source is `openai`/`claude` (Kiro translators
     map thinking themselves) (`index.js:138-143`).
  10. If `targetFormat === openai`: `filterToOpenAIFormat(result, opts)`
      normalizes hybrid bodies (`formats/openai.js:10-134`).
  11. If `targetFormat === claude`: `prepareClaudeRequest(...)` then
      `ensureTrailingUserTurn(messages, clientLastRole)`
      (`index.js:152-156`; `formats/claude.js:495-749`).
  12. Claude tool cloaking when
      `PROVIDERS[provider].quirks.cloakToolsOnOAuth` and apiKey contains
      `"sk-ant-oat"` (`index.js:160-169`).
- **Outputs:** Translated body (same JSON object, mutated/replaced). Returns
  `null`/undefined only if a translator returns falsy → `chatCore` answers
  HTTP 400 (`chatCore.js:218-221`).
- **Side effects:** Mutates `body` deeply; sets `credentials._clientSessionId`;
  may attach `_toolNameMap` (Map) and `_customToolNames` (array) to the result
  for the response side (stripped before dispatch, `chatCore.js:222-225`).
- **Dependencies:** `requestRegistry` self-registered by
  `translator/request/*.js` side-effect imports (`index.js:322-343`); provider
  registry quirks; capabilities (`getCapabilitiesForModel`); session manager.
- **Error cases:** Unknown pair with no translator → body passes through
  unchanged (silent). A translator returning falsy → 400.
- **Edge cases:** Direct routes registered: `claude:kiro` and `kiro:claude`
  (request/response); every other pair pivots through OpenAI — lossy for
  thinking, non-base64 images, tool ids, `is_error`
  (`open-sse/AGENTS.md` "Pitfalls").
- **Test evidence:** `tests/translator/golden-translator-concerns.test.js` +
  snapshots; `tests/unit/translator-request-normalization.test.js`
  (catalogued known-fail per repo CLAUDE.md — verify before relying).
- **OpenProxy comparison:** `src/core/translator/registry.rs` (1905 lines)
  mirrors this registry/pivot; `docs/parity-9router.md` lists intentional
  divergences (e.g. fail-loud missing credentials).
- **Rust migration requirements:** Preserve exact ordering — capture thinking
  and session id BEFORE translation; apply thinking AFTER translation; Claude
  finalize AFTER thinking; cloak LAST. `_toolNameMap`/`_customToolNames` must
  be carried out-of-band (Rust: return struct fields, not body keys).
- **Verification status:** VERIFIED for the pipeline skeleton; per-step
  details in RT-003…RT-012.
- **Unresolved questions:** `captureSessionId` internals
  (`utils/sessionManager.js`) not fully read — session-id derivation is
  provider-specific.

---

## RT-003 — OpenAI → Claude request (`openaiToClaudeRequest`)

- **Behavior ID:** RT-003
- **Source:** `open-sse/translator/request/openai-to-claude.js:16-198`.
- **Trigger:** `translateRequest` when `targetFormat === "claude"` and no
  direct route.
- **Inputs:** OpenAI chat body `{messages[], tools?, tool_choice?,
  temperature?, max_tokens?, response_format?}`.
- **Processing:**
  - Result skeleton: `{model, max_tokens: adjustMaxTokens(body, modelCeiling),
    stream}` (`:23-27`). `modelCeiling` = model's `maxOutput` capability.
  - `temperature` copied if present (`:30-32`).
  - All `role:"system"` messages are extracted; their text (string or joined
    parts) becomes `systemParts` (`:40-47`).
  - Non-system messages map: `user`/`tool` → `user`; `assistant` (and anything
    else) → `assistant` (`:62`).
  - Message merging (`:50-95`): consecutive same-role messages are merged into
    one Claude message; a `tool_result` block forces a flush and is emitted in
    its own `user` message; `tool_use` also flushes.
  - `cache_control:{type:"ephemeral"}` is added to the last
    cache-eligible block (text/tool_use/tool_result/image) of the LAST
    assistant message (`:99-114`).
  - `response_format` → appended to system text: `json_schema` embeds the
    schema in a fenced block with "Respond ONLY with the JSON object";
    `json_object` appends a plain JSON-only instruction (`:117-130`).
  - `result.system` = `[{text: CLAUDE_SYSTEM_PROMPT},
    {text: systemParts.join("\n"), cache_control:{ephemeral, ttl:"1h"}}]` —
    or just the Claude Code prompt when no system parts. Constant:
    `config/appConstants.js:184` = "You are Claude Code, Anthropic's official
    CLI for Claude." (`:132-143`).
  - Tools: `type !== "function"` tools pass through untouched (built-ins like
    `web_search_20250305`); function-shaped tools accept BOTH
    `{type:"function", function:{…}}` and bare `{name, description, parameters}`
    (`toolData = tool.function ?? tool`, `:164`). Output shape:
    `{name, description, input_schema}`; last tool gets
    `cache_control:{ephemeral, ttl:"1h"}` (`:146-183`).
  - `tool_choice` → `convertOpenAIToolChoice` (`:341-365`): string
    `"required"`→`{type:"any"}`; `{function:{name}}`→`{type:"tool",name}`;
    Claude-native types `auto|any|tool|none` pass through; everything else →
    `{type:"auto"}`.
  - `_toolNameMap` attached when non-empty (`:193-195`); prefix constant
    `CLAUDE_OAUTH_TOOL_PREFIX = ""` — currently NO prefix at request time
    (comment notes real Claude Code uses no prefix; cloaking adds `_ide`
    later — see RT-011).
- **Block conversions (`getContentBlocksFromMessage`, `:250-333`):**
  - `role:"tool"` → `{type:"tool_result", tool_use_id: msg.tool_call_id,
    content, is_error}` where `is_error` = `source.is_error===true ||
    source.status==="error"` (`:233-247`). OpenAI tool content arrays are
    converted: text→text block, `image_url` data-URI→base64 image block,
    http(s) URL→`{source:{type:"url"}}`, Claude image blocks pass through;
    unconvertible content is passed through unchanged (`:203-228`).
  - `user` content parts: `text`→text; `image_url` data-URI→base64 image,
    http(s)→url image; `image` block→pass; `file` block→`document` ONLY when
    parsed mime is `application/pdf` (`:266-292`).
  - `assistant`: content-part `text`/`tool_use`/`thinking` (cache_control
    stripped from thinking, `:303-307`); plus `tool_calls[]` → `tool_use`
    blocks with `input = safeParseJSON(arguments)` — invalid JSON stays a
    STRING (`:316-329`, `concerns/json.js`).
- **Outputs:** Claude Messages API body.
- **Error cases:** Invalid tool-call arguments JSON → `input` remains the raw
  string (Anthropic will 400).
- **Edge cases:** Bare-function tool shape (MiniMax, #2435); thinking blocks
  keep signature but lose cache_control; `convertToolResultContent` returns
  original payload when nothing converts (avoids empty result).
- **Test evidence:** `tests/translator/golden-*.test.js` snapshots.
- **OpenProxy comparison:** `src/core/translator/request/openai_to_claude.rs`.
- **Rust migration requirements:** Exact block ordering (text→tool_use per
  assistant message), `is_error` always emitted (Zed serde requires bool),
  PDF-only document conversion, tool merging rules.
- **Verification status:** VERIFIED.
- **Unresolved questions:** `extractTextContent` separator `"\n"` behavior on
  nested parts; whether `top_p`/`top_k`/`stop`/`seed` are intentionally NOT
  forwarded (they are not — only temperature/max_tokens/stream).

---

## RT-004 — Claude → OpenAI request (`claudeToOpenAIRequest`)

- **Behavior ID:** RT-004
- **Source:** `open-sse/translator/request/claude-to-openai.js:14-113`.
- **Trigger:** `translateRequest` when `sourceFormat === "claude"`.
- **Processing:**
  - Skeleton `{model, messages:[], stream}`; `max_tokens` via
    `adjustMaxTokens(body)` only when `body.max_tokens` set (`:22-24`).
  - `body.system` (string or block array) → ONE `role:"system"` message.
    Every block's text passes `stripAnthropicBillingHeader` which removes a
    leading `x-anthropic-billing-header:` line (`:8-11, 32-60`).
  - With `opts.preserveCacheControl` (only when target is openai AND provider
    quirk `preserveCacheControl`, `index.js:101-103`), system blocks keep
    `cache_control` as OpenAI content parts; a cache_control on a
    billing-only (textless) block transfers to the previous part (`:37-52`).
  - Messages → `convertClaudeMessage` (`:163-291`):
    - Bare-object `content` normalized to 1-element array (`:168-170`).
    - Mid-conversation `role:"system"` → `role:"user"` with
      `<instructions>\n…\n</instructions>` wrapper; empty → dropped (`:153-160,
      172-175`).
    - `text`→`{type:"text"}`; `image` base64→`image_url` data-URI (url-source
      images dropped — no conversion); `tool_use`→assistant `tool_calls[]`
      entry `{id, type:"function", function:{name, arguments:
      JSON.stringify(input||{})}}`; `tool_result`→`role:"tool"` message
      `{tool_call_id: tool_use_id, content}` where content = joined text
      parts, `""` when only images, or `JSON.stringify(block.content)` for
      other shapes (`:220-254`). Tool-result IMAGES are re-attached to the
      following user turn as `[Image from tool result <id>]` + `image_url`
      parts (`:249-252`).
    - Multiple tool_result blocks in one message → array of `role:"tool"`
      messages, optionally followed by a `user` message for leftover parts
      (`:258-264`).
    - tool_calls + text → single assistant message with `content` (collapsed)
      + `tool_calls` (`:266-274`).
    - `collapseTextParts`: lone text part → plain string (`concerns/message.js`).
  - `fixMissingToolResponsesOpenAI` — LOCAL variant scanning CONTIGUOUS
    `role:"tool"` replies after each assistant tool_calls; inserts
    `content:"[No response received]"` tool messages at the insertion point
    (`:116-149`). Distinct from the global helper (immediate-next check).
  - Tools: `{name, description:String(…), parameters: input_schema||{type:
    "object", properties:{}}}` wrapped as `{type:"function", function:{…}}`
    (`:84-93`).
  - `tool_choice`: string passthrough; `{type:"auto"|"any"|"tool"}` →
    `"auto"`/`"required"`/`{type:"function",function:{name}}`; default
    `"auto"` (`:294-304`).
  - Reasoning fields: `reasoning_effort` ← `body.reasoning_effort` ??
    `body.output_config.effort` ?? `body.reasoning.effort`; `reasoning` copied
    verbatim (`:100-110`).
- **Outputs:** OpenAI chat body.
- **Error cases:** `JSON.stringify(block.input)` on non-serializable input
  would throw — untested.
- **Edge cases:** Claude `image` blocks with `source.type:"url"` are dropped;
  tool_result with mixed text+image splits text into tool message and image
  into next user turn.
- **Test evidence:** golden translator tests.
- **OpenProxy comparison:** `src/core/translator/request/claude_to_openai.rs`.
- **Rust migration requirements:** Preserve `[No response received]` sentinel
  and the contiguous-scan semantics (NOT the global immediate-next variant).
- **Verification status:** VERIFIED.
- **Unresolved questions:** Whether `thinking`/`redacted_thinking` blocks in
  Claude input are intentionally dropped on this leg (they are — not handled
  in the switch; only preserved via `reasoning_content` aliases elsewhere).

---

## RT-005 — Gemini → OpenAI request (`geminiToOpenAIRequest`)

- **Behavior ID:** RT-005
- **Source:** `open-sse/translator/request/gemini-to-openai.js:9-157`.
  Registered for BOTH `gemini` and `gemini-cli` (`:155-156`).
- **Trigger:** `sourceFormat ∈ {gemini, gemini-cli}`.
- **Processing:**
  - Skeleton `{model, messages:[], stream}`.
  - `generationConfig.maxOutputTokens` → `max_tokens` via `adjustMaxTokens`
    on a synthetic body; `temperature`→`temperature`; `topP`→`top_p`.
    `topK`, `candidateCount`, `stopSequences`, `responseMimeType` NOT mapped
    (`:17-29`).
  - `systemInstruction` → one `role:"system"` message (text joined from
    parts, `:32-40, 146-152`).
  - `contents[]` → `convertGeminiContent` (`:76-143`):
    - role: `user`→`user`, everything else (`model`)→`assistant` (`:77`).
    - `part.text` → text part; `part.inlineData` → `image_url` data-URI via
      `encodeDataUri(mimeType, data)` — NOTE: field is read as
      `part.inlineData.mimeType`/`data` (camelCase) — see unresolved Q.
      `fileData` (remote URLs) NOT handled.
    - `part.functionCall` → assistant `tool_calls[]` with
      `id = part.functionCall.id || "call_"+name` (deterministic fallback so
      the matching functionResponse pairs, `:101-112`).
    - `part.functionResponse` → `role:"tool"` message with same id fallback
      and `content = JSON.stringify(response?.result || response || {})`
      (`:114-120`).
    - tool results are emitted BEFORE any co-located message content
      (`:139-141`).
  - `tools[].functionDeclarations[]` → OpenAI function tools
    (`parameters` passthrough, `:54-70`). `toolConfig` ignored.
- **Outputs:** OpenAI chat body.
- **Edge cases:** `thought`/`thoughtSignature` parts are ignored (dropped);
  `inlineData` uses camelCase `mimeType` while normalizeGeminiContents emits
  `mime_type` in some paths — see unresolved Q.
- **Test evidence:** golden tests.
- **OpenProxy comparison:** `src/core/translator/request/gemini_to_openai.rs`.
- **Verification status:** VERIFIED with one UNKNOWN (inlineData field casing
  — code reads `part.inlineData.mimeType`/`data`; real Gemini uses
  `mimeType`/`data` camelCase in REST v1beta, consistent; snake_case appears
  in some executor-normalized paths).
- **Unresolved questions:** `part.inlineData.mimeType` vs `mime_type` casing
  consistency across Gemini-family inputs.

---

## RT-006 — OpenAI → Gemini request (`openaiToGeminiBase` + variants)

- **Behavior ID:** RT-006
- **Source:** `open-sse/translator/request/openai-to-gemini.js:77-311`
  (base), `:314-340` (gemini / gemini-cli variants), `:343-376`
  (Cloud Code envelope), `:379-509` (Claude→envelope), `:518-526`
  (antigravity dispatch). Registered `openai→gemini`, `openai→gemini-cli`,
  `openai→antigravity`, `openai→vertex` (vertex in
  `request/openai-to-vertex.js:38-41`).
- **Trigger:** `targetFormat ∈ {gemini, gemini-cli, vertex, antigravity}`.
- **Processing (base):**
  - Skeleton `{model, contents:[], generationConfig:{}, safetySettings:
    DEFAULT_SAFETY_SETTINGS}` — 5 harm categories all `OFF`
    (`formats/gemini.js:47-53`).
  - Sampling: `temperature`→`generationConfig.temperature`,
    `top_p`→`topP`, `top_k`→`topK`, `max_tokens`→`maxOutputTokens` — ALL
    SKIPPED for Gemini-4 models (`isGemini4Model`, `:86-98`).
  - `tcID2Name` map built from assistant `tool_calls` for later name
    resolution (`:101-112`).
  - `toolResponses`: per-`tool_call_id` QUEUE of tool contents (duplicate ids
    across turns consume FIFO — #4273, `:122-130`).
  - `createToolCallIdUniquifier` (`:57-74`): first occurrence passes through;
    repeats get `-2`, `-3`, … suffixes — Gemini rejects duplicate
    functionCall ids request-wide (#4532).
  - Message mapping (`:142-277`):
    - `system` (when >1 message) → `systemInstruction` (LAST system wins —
      overwritten each occurrence); single-message `system` → user content
      (`:148-153`).
    - `user` → `{role:"user", parts}` via `convertOpenAIContentToParts`
      (`formats/gemini.js:67-122`): text→`{text}`; `image_url` data-URI→
      `inlineData{mime_type,data}`; http(s)→`fileData{fileUri,mimeType}`
      (mime guessed from URL extension, default `image/png`); `input_audio`→
      `inlineData` audio; `audio_url` data-URI→inlineData;
      `file.file_data` data-URI→inlineData.
    - `assistant`: `reasoning_content` → `{thought:true,text}` +
      `{thoughtSignature:<sig>,text:""}` parts (`:162-171`); content text→
      `{text}`; each `tool_calls` function →
      `{functionCall:{id,name:SANITIZED,args},thoughtSignature?}` where name
      sanitized to `[a-zA-Z_][a-zA-Z0-9_.:\-]{0,63}` (`:28-38, 194-206`).
      First call gets cached signature (thoughtSignatureStore by call id +
      session + model) or the variant's default signature; siblings stay
      unsigned without a cached sig (`:187-190`).
    - Assistant tool_calls are followed IMMEDIATELY by a `user` turn of
      `functionResponse` parts when responses exist OR the assistant turn is
      not last (`:219-271`): `functionResponse:{id:emitId, name:SANITIZED,
      response:{result:parsedResp}}` where parsedResp = JSON.parse(content)
      or `{result: content}` for non-JSON; non-object JSON → `{result: v}`.
      Name resolution order: this call's own name → `tcID2Name[origId]` →
      id-derived fallback (strip trailing `-N-N` segments, `:240-249`).
    - `role:"tool"` messages are NOT emitted as standalone contents — their
      content is consumed via the `toolResponses` queue when the preceding
      assistant's functionResponses are synthesized.
  - Tools (`:280-307`): accepts Claude-shape `{name,input_schema}` AND
    OpenAI `{type:"function",function:{…}}`; schema cleaned by
    `cleanJSONSchemaForAntigravity`; wrapped as `tools:[{functionDeclarations}]`.
  - `normalizeGeminiContents(contents, model)` (`formats/gemini.js:565-599`):
    merges adjacent same-role turns; strips empty parts; renames `$ref`→`_ref`
    inside functionResponse.response recursively (`:537-555`); for Gemini-4
    moves functionResponse parts to the END of merged user turns (#4802);
    prepends `{role:"user",parts:[{text:"..."}]}` when first turn isn't user;
    when last turn is `model` appends a user turn — synthetic
    `functionResponse{result:"Continue."}` per trailing functionCall, else
    `{text:"Continue."}`.
- **Variants:**
  - `openaiToGeminiRequest` — plain Gemini API shape (signature
    `DEFAULT_THINKING_AG_SIGNATURE`).
  - `openaiToGeminiCLIRequest` — same + per-tool schema cleaning;
    then `wrapInCloudCodeEnvelope` (`:343-376`): `{project, model,
    userAgent:"gemini-cli", requestId:"agent-<uuid>", request:{sessionId,
    contents, systemInstruction, generationConfig, tools,
    safetySettings?, toolConfig?}}`; `toolConfig.functionCallingConfig.mode =
    "VALIDATED"` when tools exist; `requestType` deliberately OMITTED.
  - `openaiToAntigravityRequest` (`:518-526`): model containing "claude" →
    Claude path (`openaiToClaudeRequestForAntigravity` strips the Claude Code
    system prompt + tool prefixes, `openai-to-claude.js:368-416`) wrapped by
    `wrapInCloudCodeEnvelopeForClaude` (`:379-509`) — converts Claude
    messages directly to Gemini contents with tool_use→functionCall,
    tool_result→functionResponse (name resolved via `toolUseIdToName`),
    system blocks→systemInstruction parts, `generationConfig` from
    temperature/max_tokens; else Gemini-CLI path with `userAgent:
    "antigravity"`.
  - `openaiToVertexRequest` — Gemini shape then strips `id` from
    functionCall/functionResponse and replaces thoughtSignature with the
    Vertex-native signature (`openai-to-vertex.js:10-35`).
- **Outputs:** Provider-native body (Gemini `contents` or Cloud Code envelope).
- **Error cases:** Gemini 400 INVALID_ARGUMENT on duplicate functionCall ids
  (mitigated by uniquifier); schema keywords rejected (mitigated by
  cleanJSONSchema).
- **Edge cases:** Empty-string tool result → `functionResponse.response.
  result` may be `""`; `role:"system"` as only message → becomes user turn.
- **Test evidence:** golden tests + `tests/unit/` gemini cases.
- **OpenProxy comparison:** `src/core/translator/request/openai_to_gemini.rs`,
  `openai_to_vertex.rs`, `antigravity_to_openai.rs` (note: OpenProxy also has
  `antigravity_to_openai` request direction).
- **Rust migration requirements:** This is the most intricate request
  translator — implement the toolResponses FIFO queue, id uniquifier,
  thought-signature caching interface, and `normalizeGeminiContents` exactly.
- **Verification status:** VERIFIED.
- **Unresolved questions:** `thoughtSignatureStore` persistence semantics
  (session-scoped? TTL?) not fully read; `isGemini4Model` list source.

---

## RT-007 — OpenAI ↔ OpenAI Responses API request

- **Behavior ID:** RT-007
- **Source:** `open-sse/translator/request/openai-responses.js:22-253`
  (`openaiResponsesToOpenAIRequest`), `:321-463`
  (`openaiToOpenAIResponsesRequest`); helpers
  `translator/formats/responsesApi.js:11-77, 84-194`.
- **Trigger:** `sourceFormat`/`targetFormat === "openai-responses"`.
- **Responses→Chat (`openaiResponsesToOpenAIRequest`):**
  - `instructions` → first `role:"system"` message (`:29-31`).
  - `input[]` items grouped into turns (`:64-164`): `message` items convert
    content `input_text`/`output_text`→`{type:"text"}`, `input_image`→
    `image_url` (`image_url` string or `file_id`, `detail` default `"auto"`);
    empty/whitespace string input → `[{message, role:user,
    content:[{input_text,"..."}]}]`; empty array → same placeholder (#389).
  - `function_call`/`custom_tool_call` → accumulated into ONE assistant
    message's `tool_calls[]` (`call_id`→`id`, arguments stringified;
    custom tools get `{input: string}` arguments). Nameless calls skipped
    (#444). `custom_tool_call` names recorded in `_customToolNames`
    (`:104-128, 232`).
  - `function_call_output`/`custom_tool_call_output` → `role:"tool"` messages
    (`call_id`→`tool_call_id`, output stringified if needed) — flushed
    immediately, not queued (`:129-148`). NOTE: differs from the older
    `convertResponsesApiFormat` helper which QUEUES tool results
    (`responsesApi.js:156-168`) — the registered translator does NOT use that
    helper for ordering; verify which path is live (registered fn is
    `openaiResponsesToOpenAIRequest`).
  - `additional_tools` items' `tools[]` merged into `body.tools`
    (`:149-151, 181-184`).
  - `reasoning` items: summary text/content text buffered into
    `pendingReasoning`, `encrypted_content` into `pendingReasoningEncrypted`;
    attached to the NEXT assistant message as `reasoning_content` +
    `encrypted_content` (store=false continuity, `:44-62, 152-163`).
  - Tools: Responses function tools `{type:"function", name, description,
    parameters, strict}` → Chat `{type:"function", function:{name,
    description, parameters:normalizeToolParameters, strict}}`; nameless or
    over-128-char names truncated to 128 (`MAX_TOOL_NAME_LEN`); `custom`
    type → function with `{input:string}` schema (`:185-231`). Hosted tools
    without `name` dropped.
  - `max_output_tokens`→`max_tokens` (only when `max_tokens` absent);
    `reasoning.effort`→`reasoning_effort`; deletes `input`, `instructions`,
    `include`, `prompt_cache_key`, `store`, `reasoning`, `client_metadata`
    (`:234-251`).
- **Chat→Responses (`openaiToOpenAIResponsesRequest`):**
  - If body already has `input` → passthrough with `stream:true` forced and
    `max_tokens`/`max_completion_tokens`→`max_output_tokens` (`:322-332`).
  - Else builds `{model, input:[], stream:true, store:false}` (`:334-339`).
  - First `system`/`developer` message → `instructions` (text extracted from
    string or content array); subsequent system messages are DROPPED
    (`:345-353, 423-426`).
  - Assistant messages preceded by a synthesized `reasoning` item when
    `reasoning_content`/`reasoning`/`reasoning_details` or
    `encrypted_content`/`reasoning_encrypted_content`/
    `reasoning.encrypted_content` present (`buildReasoningInputItem`,
    `:286-316, 361-364`).
  - user/assistant content: text→`input_text`/`output_text`; `image_url`→
    `input_image` (url string + `detail:"auto"` default); unknown block types
    serialized as text via `c.text||c.content||JSON.stringify(c)` (`:366-384`).
    Empty content → no message item pushed.
  - `tool_calls` → `function_call` items (`call_id = clampResponsesCallId(id)`
    — 64-char cap or `call_<ts>_<seq>`; name truncated 128; arguments
    coerced: valid JSON string passthrough, else `"{}"`) (`:399-411`,
    `responsesApi.js:27-57`).
  - `role:"tool"` → `function_call_output` (`call_id` clamped, output coerced
    to string) (`:413-420`).
  - tools → Responses shape; `parameters` normalized to always include
    `properties:{}` (`:275-279, 428-445`).
  - Passthrough fields: `temperature`, `max_output_tokens` (from
    max_output_tokens ?? max_completion_tokens ?? max_tokens), `top_p`,
    `reasoning` (object passthrough OR `{effort, summary:"auto"}` from
    `reasoning_effort`), `service_tier`, `prompt_cache_key` (`:447-460`).
    `stream` always `true`, `store` always `false`.
- **Outputs:** Chat body or Responses body respectively.
- **Error cases:** `clampResponsesCallId`/`coerceResponsesArguments` prevent
  upstream InputValidationError (#393).
- **Edge cases:** `custom_tool_call` freeform input wrapped as
  `{input: "<raw>"}` JSON arguments on the chat side and unwrapped again on
  the way back (see RS-005).
- **Test evidence:** `tests/unit/openai-responses-nonstream.test.js`.
- **OpenProxy comparison:** `src/core/translator/request/openai_responses.rs`.
- **Rust migration requirements:** `store:false` + `stream:true` are pinned —
  do not let client `stream:false` leak upstream (handled later by
  sseToJsonHandler).
- **Verification status:** VERIFIED.
- **Unresolved questions:** `convertResponsesApiFormat` in
  `formats/responsesApi.js` appears to be dead/legacy code superseded by the
  registered translator — confirm no other caller.

---

## RT-008 — Claude request finalization (`prepareClaudeRequest` + helpers)

- **Behavior ID:** RT-008
- **Source:** `open-sse/translator/formats/claude.js` — `prepareClaudeRequest`
  `:495-749`, `normalizeClaudePassthrough` `:221-346`, `anchorClaudeCache`
  `:395-465`, `fixToolUseOrdering` `:116-170`, `ensureTrailingUserTurn`
  `:355-359`, `hoistToolResultImages` `:473-493`, `lastCacheableToolIndex`
  `:20-26`, `hasValidContent` `:48-57`.
- **Trigger:** After `applyThinking`, when `targetFormat === "claude"`
  (`index.js:152-156`); ALSO on claude→claude passthrough via
  `normalizeClaudePassthrough` + `anchorClaudeCache`
  (`chatCore.js:215, 335`).
- **Processing (`prepareClaudeRequest`):**
  1. `dropOutputConfig` quirk → delete `output_config` (`:497-499`).
  2. `context_management` deleted unless provider is `claude` or
     `anthropic-compatible-*` (`:506-509`).
  3. `thinkingOffType` capability: `thinking.type==="disabled"` →
     `{type: caps.thinkingOffType}`; `output_config.effort` xhigh/max→high
     for `between_tools` (`:514-520`).
  4. `forcedToolChoice === false` capability: `tool_choice` any/tool →
     `{type:"auto"}` preserving `disable_parallel_tool_use` (`:521-524`).
  5. `max_tokens` clamp to model `maxOutput` ceiling; then reconcile vs
     `thinking.budget_tokens`: raise max_tokens to budget+1024 (≤ceiling),
     else shrink budget to max_tokens-1024 (min 1024) (`:530-547`).
  6. `system[]`: strip all cache_control; last block gets
     `{ephemeral, ttl:"1h"}` (`:550-558`).
  7. Messages pass 1: normalize bare-object content→array (strip its
     cache_control), delete all block cache_control, drop messages without
     valid content — EXCEPT a final assistant message which is always kept
     (`:561-583`; contentful = text with trim, tool_use, tool_result, image,
     document, container_upload).
  8. `fixToolUseOrdering`: in assistant messages containing tool_use, drop
     content blocks AFTER the first tool_use (keep thinking + tool_use +
     pre-tool text); then merge consecutive same-role messages with
     tool_result blocks FIRST (`:116-170`).
  9. `ensureTrailingUserTurn(filtered, originalLastRole)`: if cleanup left
     an assistant turn last AND the client did not itself end on assistant,
     append `{role:"user", content:[{type:"text", text:"Continue."}]}`
     (`:355-359, 588`).
  10. Pass 2 (reverse): first assistant-with-content from the end gets
      `cache_control:{ephemeral}` on its last non-thinking block; for
      thinking-capable providers (`claude`, `anthropic-compatible-*`,
      `deepseek`, plus deepseek models on opencode-go), thinking blocks are
      filtered: claude keeps only valid-signature blocks; anthropic-
      compatible gets `DEFAULT_THINKING_CLAUDE_SIGNATURE`; deepseek keeps
      as-is; empty-thinking blocks always dropped; when thinking enabled +
      tool_use present + no kept thinking → unshift placeholder
      `{type:"thinking", thinking:".", signature?}` (`:608-671`,
      `buildThinkingPlaceholder :185-200`).
  11. Tools: for non-`claude` providers, filter to `type` absent/`"function"`
      (or provider `claudeSupportedToolTypes` whitelist), normalize
      `{function:{…}}`→`{name,description,input_schema}`, strip `type`
      unless whitelist (`:675-712`); last cacheable tool (not
      `defer_loading`) gets `{ephemeral, ttl:"1h"}`; empty tools → delete
      `tools`+`tool_choice` (`:714-728`).
  12. `provider !== "claude" && !anthropic-compatible-*` →
      `hoistToolResultImages`: image blocks inside tool_result.content are
      moved to the enclosing user message as `[Image from tool result <id>]`
      text + image blocks; tool_result keeps text or
      `(image attached below)` (`:473-493, 734-736`).
  13. `markFinalToolResults`: if ≤3 cache markers and last message is user
      containing tool_result without cache_control → mark its last
      cacheable block (`:380-388, 739`).
  14. Cloaking for `claude`/`anthropic-compatible-*` with apiKey:
      `applyCloaking(body, apiKey, sessionId)` — billing header + fake
      user_id (`:741-746`; see RT-011).
- **`normalizeClaudePassthrough` (native claude→claude):** thinking adaptive→
  `{enabled, budget_tokens:10000}` on Haiku <5 (`:175-179, 225-227`);
  strip `output_config.effort` on same; wrap bare content objects; fold
  mid-conversation `role:"system"` messages into adjacent user turn as text
  (copy-on-write); drop invalid-signature thinking blocks; drop
  `server_tool_use` blocks with non-`srvtoolu_` ids AND their orphaned
  tool_result/web_search_tool_result; when thinking enabled + tool_use + no
  kept thinking → prepend placeholder; drop empty text/thinking blocks and
  emptied messages; `ensureTrailingUserTurn` (`:221-346`).
- **`anchorClaudeCache` (passthrough re-anchor, runs LAST):** strip
  cache_control from `defer_loading` tools; system last block + last
  cacheable tool → 1h; if total markers ≥4 → `capCacheControlBlocks` keeps
  head anchors + tail-most others (max 4 total); else strip all message
  markers, anchor last assistant's last cacheable block (5m), else last
  message, plus `markFinalToolResults` (`:395-465`).
- **Outputs:** Anthropic-valid request body.
- **Error cases:** Anthropic 400s this prevents: assistant prefill, empty
  text blocks, >4 cache markers, thinking without signature, foreign
  server_tool_use ids, defer_loading+cache_control combo.
- **Edge cases:** Final assistant always survives filtering (prefill);
  `container_upload` counts as contentful.
- **Test evidence:** `tests/unit/` claude-format tests; openproxy has
  `claude_format` test target.
- **OpenProxy comparison:** `src/core/translator/request/claude_format.rs`.
- **Rust migration requirements:** Highest-risk module — cache_control
  budget (max 4), ordering fixes, thinking signature validation
  (`utils/claudeSignature.js`), placeholder insertion rules.
- **Verification status:** VERIFIED.
- **Unresolved questions:** `isValidClaudeSignature` algorithm
  (`utils/claudeSignature.js`) not read; `applyCloaking` details beyond
  billing header/user_id.

---

## RT-009 — Tool-call ID hygiene (`ensureToolCallIds`, `fixMissingToolResponses`)

- **Behavior ID:** RT-009
- **Source:** `open-sse/translator/concerns/toolCall.js:1-181`.
- **Processing:**
  - `TOOL_ID_PATTERN = /^[a-zA-Z0-9_-]+$/` (Anthropic requirement).
  - Invalid/missing ids → `sanitizeToolId` (strip bad chars) or
    `generateToolCallId(msgIdx, tcIdx, toolName)` =
    `call_msg<i>_tc<j>_<sanitizedName>` (`:6-17, 27-74`). Applies to
    `tool_calls[].id`, `role:"tool".tool_call_id`, `tool_use.id`,
    `tool_result.tool_use_id`.
  - `ensureToolCallIds` also defaults `tc.type="function"` and stringifies
    object `arguments`.
  - `fixMissingToolResponses`: for each assistant message with tool ids, if
    the IMMEDIATELY following message lacks tool results for ANY of the ids,
    insert `role:"tool"` empty-content messages for ALL missing ids right
    after (`:123-154`). Skipped entirely for `targetFormat==="kiro"`.
  - `fallbackToolCallId(index)` = `call_<ts>` or `call_<index>_<ts>` — used
    in streaming when provider omits ids (`:9-11`).
- **Verification status:** VERIFIED.

---

## RT-010 — Modality stripping + remote image prefetch

- **Behavior ID:** RT-010
- **Source:** `open-sse/translator/concerns/modality.js:135-168`;
  `concerns/prefetch.js:80` (`prefetchRemoteImages`);
  `concerns/image.js:451-499` (`fetchImageAsBase64`).
- **Trigger:** `chatCore.js:184-194` before translation, skipped on
  passthrough.
- **Processing:** `stripUnsupportedModalities(body, sourceFormat, caps)` —
  when model caps say `vision`/`audioInput`/`pdf === false`, removes the
  corresponding blocks per source format (OpenAI `image_url`/`image`/
  `input_audio`/`audio_url`/`file`; Claude `image`/`document`; Responses
  `input_image`/`input_file`; Gemini `inlineData`/`fileData` by mime prefix)
  and appends ONE text placeholder per removed kind —
  `[image omitted: model has no vision support]` on the LAST message,
  `[Previous image omitted from context.]` on earlier ones (`modality.js:8-19`).
  Also deletes `msg.images`, filters `experimental_attachments`/`attachments`
  image entries for vision=false (`:66-77`).
- `prefetchRemoteImages`: converts remote `http(s)` image URLs to base64
  data-URIs for targets that can't fetch URLs. `fetchImageAsBase64` is
  SSRF-hardened: resolves DNS once, rejects private/reserved IPs
  (10/8, 172.16/12, 192.168/16, 169.254/16, 127/8, 100.64/10, ::1, fc/fd/fe80,
  IPv4-mapped), `redirect:"manual"`, `MAX_IMAGE_BYTES` cap while streaming,
  magic-byte mime verification (PNG/JPEG/GIF/WEBP/BMP signatures),
  `FETCH_TIMEOUT_MS` (`image.js:394-499`).
- **Port status:** `stripUnsupportedModalities` ported to
  `rust/translator-concerns` (33 exports); mutations cross the bridge as
  replayable edits (`{"$ref":i}` items + `op:"delete"`/`op:"set"`),
  `{edits,error}` preserves partial mutation on throws. `prefetchRemoteImages`
  and `fetchImageAsBase64` remain `js_only` (network/SSRF).
- **Verification status:** VERIFIED.
- **OpenProxy comparison:** `src/core/translator/helpers/modality_helper.rs`,
  `image_helper.rs`; parity doc notes "SSRF checks on image prefetch" as an
  INTENTIONAL Rust difference (stricter).

---

## RT-011 — Claude tool cloaking (anti-ban)

- **Behavior ID:** RT-011
- **Source:** `open-sse/utils/claudeCloaking.js` (`cloakClaudeTools`,
  `applyCloaking`, `decloakStreamChunk`, `decloakToolNames`);
  trigger `translator/index.js:160-169`; suffix constant
  `config/appConstants.js:91` `CLAUDE_TOOL_SUFFIX = "_ide"`.
- **Trigger:** `targetFormat==="claude"` (or claude passthrough) AND
  `PROVIDERS[provider].quirks.cloakToolsOnOAuth` AND apiKey contains
  `"sk-ant-oat"`.
- **Processing:** Client tools renamed `name`→`name+"_ide"` in `tools[]`,
  `tool_use` blocks in messages, `tool_reference` blocks inside
  tool_result content, and forced `tool_choice.name`; built-in tools
  (carrying `type`) NOT renamed; CC decoy tools (`CC_DEFAULT_TOOLS`,
  `appConstants.js:95`) appended after client tools; `_toolNameMap`
  (suffixed→original) attached to body for response-side decloaking.
- **Response side:** `decloakStreamChunk(chunk, toolNameMap)` in
  `translateResponse` same-format path and `decloakToolNames` on non-stream
  bodies; `restoreToolNames`/`restoreToolNames` from
  `utils/opencodeFingerprint.js` handles a SECOND rename mechanism
  (opencode fingerprint: `read`→`read_client` collisions).
- **Verification status:** PARTIAL — cloaking trigger verified; full
  `applyCloaking` (billing header + fake user_id JSON) read partially;
  `opencodeFingerprint.js` not read.
- **Unresolved questions:** `CC_DEFAULT_TOOLS` contents; whether decoy tools
  affect `tool_choice` auto behavior upstream.

---

## RT-012 — Thinking/reasoning normalization

- **Behavior ID:** RT-012
- **Source:** `open-sse/translator/concerns/thinkingUnified.js` (full file
  read), `concerns/thinking.js` (maps), `concerns/reasoning.js`.
- **Processing summary:**
  - `captureThinking(body)` BEFORE translation extracts unified intent
    `{mode: none|auto|level|budget, level?, budget?, display?}` from
    (priority): `output_config.effort` → `reasoning_effort` /
    `reasoning.effort` → `thinking{type:disabled|adaptive|enabled,
    budget_tokens}` → `thinkingConfig.thinkingLevel/thinkingBudget` →
    `enable_thinking`/`thinking_budget` (Qwen) (`thinkingUnified.js:50-103`).
    `display:"summarized"` captured from `reasoning.summary` or implied by
    `reasoning_effort` (`:116-126`).
  - Model-name suffix `model(level|budget|auto|none)` parsed by `parseSuffix`
    — e.g. `claude-xhigh(8192)`; suffix overrides everything (`:34-46`).
  - `applyThinking` resolves native format via provider `thinkingFormat`,
    transport-level `thinkingFormat`, or model capabilities; strips ALL known
    thinking fields then re-applies per format (`:453-476`, `applyFormat`
    `:266-447`):
    - `openai`: `reasoning_effort` = level (normalized vs supportedLevels;
      max/xhigh→xhigh unless supported); none→`"none"` when canDisable.
    - `openai-responses`: `reasoning:{effort, summary:"auto"}`; none→delete
      reasoning.
    - `claude-adaptive`: `thinking:{type:"adaptive",display?}` +
      `output_config.effort` (minimal→low, xhigh gated, auto→high).
    - `claude-budget`: `thinking:{type:"enabled",budget_tokens}` (auto→no
      budget); none→`{type:"disabled"}`.
    - `gemini-level`: `generationConfig.thinkingConfig={thinkingLevel,
      includeThoughts}` + `maxOutputTokens` floor per level
      (minimal 4096 / low 8192 / medium 16384 / high 65535, capped by model
      maxOutput) (`:197-246, 319-327`).
    - `gemini-budget`: `thinkingConfig={thinkingBudget, includeThoughts:
      true}` (auto→-1) + output floor (≤1024→8192, ≤8192→16384,
      ≤24576→32768, else 65535; auto→32768).
    - `zai`, `qwen`, `deepseek`, `kimi`, `minimax`, `hunyuan`, `step`,
      `nous`, `tokenrouter`, `kiro`, `commandcode` — per-provider shapes
      (`:335-443`).
  - Level↔budget maps (`thinking.js:188-239`): minimal 512, low 1024,
    medium 8192, high 24576, xhigh 32768, max 128000; budget→level
    thresholds 768/4096/16384/28672/80384.
  - Models without `caps.reasoning` → `stripAll` removes every thinking
    field (`:461-464, 249-263`).
- **Verification status:** VERIFIED (config tables are large — spot-check
  per-provider branches against `providers/capabilities.js` during impl).
- **Unresolved questions:** `getThinkingLevels` source
  (`providers/thinkingLevels.js`) not read.
