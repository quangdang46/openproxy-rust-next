# Tool Calling — End-to-End — 9Router Core Engine (Part A)

Scope: tool definitions, tool calls, tool results, and tool-choice across
the OpenAI ↔ Claude ↔ Gemini ↔ Responses formats, request AND response,
streaming AND non-streaming.
Reference: `reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`,
`open-sse/`.

---

## TC-001 — Tool definition format matrix (request side)

| Source format | Tool decl shape | → OpenAI intermediate | → Claude | → Gemini |
|---|---|---|---|---|
| OpenAI chat | `{type:"function", function:{name,description,parameters,strict?}}` | passthrough | `{name, description, input_schema: parameters||input_schema||{type:"object",properties:{},required:[]}}`; non-function `type` tools pass through as-is (`openai-to-claude.js:146-183`) | `functionDeclarations:[{name:SANITIZED, description, parameters:cleanJSONSchema}]` inside `tools:[…]` (`openai-to-gemini.js:280-307`) |
| Claude | `{name, description, input_schema, type?}` | `{type:"function", function:{name, description:String(…), parameters: input_schema||{type:"object",properties:{}}}}` (`claude-to-openai.js:84-93`) | passthrough + `prepareClaudeRequest` tool fixes (RT-008 §11) | same as OpenAI path (accepts `{name,input_schema}` directly, `openai-to-gemini.js:284-291`) |
| Gemini | `tools:[{functionDeclarations:[{name,description,parameters}]}]` (+ `toolConfig`) | flattened to OpenAI function tools (`gemini-to-openai.js:54-70`) | via OpenAI leg | n/a (source) |
| Responses API | `tools:[{type:"function",name,description,parameters,strict}]` or `{type:"custom",…}` | function→`{type:"function",function:{…}}`; custom→function with `{input:string}` schema + name tracked in `_customToolNames`; hosted tools w/o name dropped; additional_tools merged (`openai-responses.js:181-231`) | via OpenAI leg | via OpenAI leg |

- **Verification status:** VERIFIED (per RT-003/004/005/006/007).

---

## TC-002 — Tool name constraints & sanitization

- **Gemini function names:** `sanitizeGeminiFunctionName` — replace
  `[^a-zA-Z0-9_.:\-]`→`_`, prefix `_` if first char not `[a-zA-Z_]`,
  truncate 64 (`openai-to-gemini.js:28-38`). Applied to functionCall AND
  functionResponse names AND functionDeclarations.
- **Claude tool_use.id / tool_result.tool_use_id:** must match
  `^[a-zA-Z0-9_-]+$`; invalid → sanitized or regenerated
  `call_msg<i>_tc<j>_<name>` (`concerns/toolCall.js:6-74`).
- **OpenAI tool_calls[].id / tool_call_id:** same pattern enforced by
  `ensureToolCallIds` for ALL formats (runs pre-translation).
- **Responses call_id:** max 64 chars → truncated or
  `call_<ts>_<seq>` (`formats/responsesApi.js:27-37`); tool NAME max 128
  chars truncated (`openai-responses.js:17,195,407,437`).
- **Claude tool `type` field:** defaulted to `"custom"` ONLY for providers
  with `quirks.requireClaudeToolType` (MiniMax) — unconditional defaulting
  breaks DeepSeek's Anthropic endpoint (#3905) (`concerns/toolCall.js:
  165-181`; `chatCore.js:277-279`).
- **Verification status:** VERIFIED.

---

## TC-003 — Tool call IDs: pairing rules per format

- **OpenAI:** `tool_calls[].id` ↔ `role:"tool".tool_call_id` must match;
  `ensureToolCallIds` guarantees pattern; `fixMissingToolResponses` inserts
  empty `role:"tool"` replies (content `""`) for missing ids
  (`concerns/toolCall.js:123-154`); claude→openai leg uses `"[No response
  received]"` sentinel instead (`claude-to-openai.js:116-149`).
- **Claude:** `tool_use.id` ↔ `tool_result.tool_use_id`; tool_result must
  be in a `user` message; `fixToolUseOrdering` drops content after tool_use
  in assistant messages and merges same-role turns with tool_results first
  (`formats/claude.js:116-170`); `prepareClaudeRequest` guarantees a
  trailing user turn.
- **Gemini:** NO native call id in standard API — 9router synthesizes
  `call_<name>` when absent (`gemini-to-openai.js:105`) and pairs
  functionCall↔functionResponse by that id; request-side, tool responses
  are queued per ORIGINAL tool_call_id (FIFO for duplicate ids, #4273) and
  emitted ids are uniquified (`-2`,`-3`…) request-wide (#4532)
  (`openai-to-gemini.js:57-74,122-130,219-271`). Vertex strips ids
  entirely (`openai-to-vertex.js:22-31`).
- **Responses:** `call_id` ↔ `function_call_output.call_id`; clamped to 64
  chars (`formats/responsesApi.js:34-37`).
- **Verification status:** VERIFIED.

---

## TC-004 — Streaming tool-call chunk contract (OpenAI output)

- First fragment carries `id` + `function.name` + `arguments:""`; later
  fragments carry `index` + `function.arguments` deltas only.
- 9router MUST mint/reuse ids when a fragment opens a NEW `index` without
  id — `ensureStreamToolCallIds` (`utils/streamHelpers.js:69-111`) applied
  in BOTH translate (`index.js:194-197`) and passthrough
  (`stream.js:194`) paths; `fallbackToolCallId` = `call_<ts>` /
  `call_<index>_<ts>` (`concerns/toolCall.js:9-11`). Strict clients
  (@ai-sdk/openai-compatible) abort otherwise (#4992).
- Same-format passthrough ALSO runs `decloakStreamChunk` +
  `restoreToolNames` — cloaked `_ide` names and fingerprint aliases are
  restored even without format conversion (`index.js:190-199`).
- **Verification status:** VERIFIED.

---

## TC-005 — Streaming tool calls per target format

- **→ OpenAI (from Claude):** `content_block_start{tool_use}` → tool_call
  chunk (index allocated sequentially via `state.toolCallIndex`); name
  restored from `toolNameMap`; `input_json_delta` appended to
  `function.arguments` AND forwarded as argument delta chunk
  (`response/claude-to-openai.js:62-77,91-103`). Server-side built-in
  tools (`server_tool_use`) are SKIPPED entirely (`:55-58,83`).
- **→ Claude (from OpenAI):** tool args BUFFERED per index; on
  `finish_reason`, `sanitizeToolArgs` fixes `Read` params then emits ONE
  `input_json_delta` + `content_block_stop` (`response/openai-to-claude.js:
  213-244`). Tool block opens only on fragment WITH id (`:187-211`).
- **→ OpenAI (from Gemini):** each `functionCall` part → complete tool_call
  chunk (name via toolNameMap, id = `functionCall.id ||
  <name>-<ts>-<idx>`, full `JSON.stringify(args)`); thoughtSignature stored
  for request replay; `geminiToolCallCount` tracked separately so
  finish_reason upgrades STOP→tool_calls (`response/gemini-to-openai.js:
  17-38,107-112,138-142`).
- **→ Responses (from OpenAI):** see RS-005 — waits for id+name before
  `output_item.added`; parallel calls keyed by item.id; custom_tool_call
  input buffered and emitted once unwrapped.
- **→ OpenAI (from Responses):** see RS-006 — index assigned at
  `output_item.added` keyed by item id; argument deltas routed by
  `item_id`; full arguments emitted once if no deltas seen.
- **Verification status:** VERIFIED.

---

## TC-006 — Tool results in requests (all directions)

- **OpenAI `role:"tool"`:** `tool_call_id` + string `content`; content
  arrays with image parts converted per target (Claude: image→tool_result
  image block or hoisted to user turn RT-008 §12; Gemini: consumed via
  toolResponses queue → `functionResponse.response.result` =
  JSON.parse(content) or `{result: content}`).
- **Claude `tool_result` block (in user message):** `tool_use_id`,
  `content` (string|blocks), `is_error` ALWAYS emitted as bool
  (`is_error===true || status==="error"`, `openai-to-claude.js:233-247`);
  images inside tool_result.content: Anthropic keeps them; other
  Claude-compatible providers get them HOISTED to user message with
  `[Image from tool result <id>]` marker (`formats/claude.js:473-493`);
  OpenAI direction re-attaches as `image_url` parts in the following user
  message (`claude-to-openai.js:246-252`).
- **Gemini `functionResponse` part:** `{name:SANITIZED(id-resolved),
  response:{result: parsed}}`; `$ref` keys renamed `_ref` recursively in
  response payloads (`formats/gemini.js:537-555`); for Gemini-4 models
  functionResponse parts moved to END of merged user turns (#4802,
  `formats/gemini.js:557-562`).
- **Responses `function_call_output`:** `call_id` (clamped 64), `output`
  coerced to string (array→joined text, object→JSON) (`responsesApi.js:
  60-77`).
- **Missing results:** inserted empty/sentinel replies — see TC-003.
- **Verification status:** VERIFIED.

---

## TC-007 — `tool_choice` mapping

- **→ Claude** (`openai-to-claude.js:341-365`): `"required"`→`{type:"any"}`;
  `{function:{name}}`→`{type:"tool",name}`; native
  `auto|any|tool|none` passthrough; default `{type:"auto"}`.
- **Claude → OpenAI** (`claude-to-openai.js:294-304` + `formats/openai.js:
  120-130`): `"any"`→`"required"`, `"tool"`→`{type:"function",
  function:{name}}`, `"auto"`→`"auto"`, string passthrough, default
  `"auto"`.
- **Gemini:** `toolConfig.functionCallingConfig.mode:"VALIDATED"` set on
  envelopes when tools exist (`openai-to-gemini.js:369-373,485-488`);
  `tool_choice` itself NOT mapped to Gemini mode.
- **Responses:** `tool_choice` not explicitly mapped in
  `openaiToOpenAIResponsesRequest` — passes through via `...body` spread?
  NO — result object is built field-by-field; `tool_choice` is NOT copied
  (verify: lines 334-462 list copied fields; tool_choice absent →
  **dropped**, likely intentional/unknown — flag).
- **prepareClaudeRequest:** `forcedToolChoice===false` models downgrade
  any/tool→auto preserving `disable_parallel_tool_use`
  (`formats/claude.js:521-524`).
- **Verification status:** PARTIAL — Responses tool_choice drop needs
  confirmation (grep for tool_choice in openai-responses.js shows none).
- **Unresolved questions:** Whether dropping `tool_choice` on
  chat→responses is intentional; Gemini `toolConfig.mode` values other
  than VALIDATED never emitted.

---

## TC-008 — Tool-call argument integrity

- `safeParseJSON(str, fallback)`: non-string passthrough; parse error →
  fallback = the raw string for Claude `input` (`openai-to-claude.js:325`)
  and `null` via `tryParseJSON` for Gemini args (`formats/gemini.js:134-136`).
- Gemini `functionCall.args`: `tryParseJSON(tc.function?.arguments||"{}")`
  → object; functionResponse wraps non-object as `{result: v}`
  (`openai-to-gemini.js:251-256`).
- Responses `arguments`: `coerceResponsesArguments` — valid JSON string
  passthrough; object→JSON.stringify; invalid/empty→`"{}"` (`responsesApi.js:
  42-57`).
- OpenAI→Claude streaming: args buffered and sanitized at finish —
  `sanitizeToolArgs` only special-cases tool named `Read` (limit/offset
  numeric strings→numbers, limit clamp ≤2000 ≥1 else delete, offset≥0,
  `pages` only for `*.pdf` + `^\d+(-\d+)?$`) (`response/openai-to-claude.js:
  14-47`). Other tools' args pass through unvalidated.
- **Verification status:** VERIFIED.

---

## TC-009 — Dedup, cloaking & fingerprinting of tools

- `dedupeTools(translatedBody.tools, {clientTool, model, messages})` runs
  post-translation for ALL providers — strips MCP-equivalent built-ins and
  same-name duplicates (DeepSeek rejects dup names) (`chatCore.js:230-238`;
  `utils/toolDeduper.js` not read — PARTIAL).
- Claude cloaking (RT-011): `_ide` suffix rename incl. tool_reference and
  tool_choice; decoy tools appended; `_toolNameMap` carried to response
  side for decloaking (stream + non-stream + passthrough).
- Opencode fingerprint (`utils/opencodeFingerprint.js`): second rename map
  (`read`→`read_client` style) merged into `toolNameMap` via
  `takeRenamedToolNames(translatedBody)` (`chatCore.js:413-416`);
  `restoreToolNames` applied to streamed chunks AND non-stream bodies.
  File not read — PARTIAL.
- **Verification status:** PARTIAL (deduper + fingerprint internals not
  read).

---

## TC-010 — TTS/tool stripping & misc guards

- TTS models: `role:"tool"` messages filtered out and `tools` deleted
  (`chatCore.js:265-269`).
- `normalizeThinkingConfig`: `body.thinking` deleted when last message is
  neither user nor tool (tool results continue a user turn and KEEP
  thinking intent, `services/provider.js:171-177`).
- `rtk/` token savers compress `tool_result` content pre-translate for
  cursor only, post-translate otherwise; skip `is_error`/`status:"error"`
  results (fail-open) — see `open-sse/AGENTS.md` + sibling migration docs.
- **Verification status:** VERIFIED for chatCore guards; RTK internals
  PARTIAL (out of detail scope here).
