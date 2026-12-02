# openai-to-claude (request) — behavioral spec

Source: `js/9router/open-sse/translator/request/openai-to-claude.js`
(423 lines, two exports).
Port: `rust/openai-to-claude-request` (RUST_PASS).
Registers OPENAI → CLAUDE (`reqFn` slot).

## Contract

Two exports, both `(model, body, stream)`:

- `openaiToClaudeRequest(model, body, stream)` → Claude request
  `{model, max_tokens, stream, temperature?, messages, system, tools?,
  tool_choice?, _toolNameMap?}`.
- `openaiToClaudeRequestForAntigravity(model, body, stream)` → same, then
  post-processes: drops `system` blocks whose text contains
  `"You are Claude Code"` (deletes `system` when emptied), strips the
  `CLAUDE_OAUTH_TOOL_PREFIX` (`""` — no-op today) from `tools[].name` and
  from `tool_use` blocks in `messages[].content`.

Pure functions — no state, no entropy. Staged contract is 4-arg
`(model, body, stream, env)` where `env = {maxOutput}` carries
`getCapabilitiesForModel(null, model).maxOutput`: the Rust port cannot
call the capabilities crate (every crate exports the shared
`rustAnythingWireInit` napi symbol — confirmed collision), so the JS
adapter performs the same lookup and injects it. `env?.maxOutput ||
undefined` inside the port reproduces the original's `|| undefined`.

Deps: `adjustMaxTokens` (formats/maxTokens.js — wireSafe gate →
`max-tokens` crate `port::adjust_max_tokens` with `napi-compat` feature;
non-wire-safe falls back to the inlined orig port — unreachable through
the real wire), `safeParseJSON` (JSON.parse + `1e999`-style overflow
literal masking), `parseDataUri` (concerns/image.js), `extractTextContent`
(formats/gemini.js — `c.type === "text"` filter, `\n` join with JS
ToString), `CLAUDE_SYSTEM_PROMPT`, `DEFAULT_MAX_TOKENS=64000` /
`DEFAULT_MIN_TOKENS=32000`, `ROLE`/`OPENAI_BLOCK`/`CLAUDE_BLOCK`,
`CLAUDE_OAUTH_TOOL_PREFIX=""`.

## Behavior

Evaluation order (error order observable): `getCapabilitiesForModel`
lookup (throws propagate) → `adjustMaxTokens(body, ceiling)` — first
`body` access is `max_tokens` → `body.temperature !== undefined` (null
IS copied) → `body.messages` → `body.response_format` → `body.tools` →
`body.tool_choice` (truthy).

### result skeleton

`{model, max_tokens, stream}` literal first; `temperature` appended when
`!== undefined`; `messages` then `system` always present.

### messages

- System extraction: `body.messages` truthy AND `Array.isArray` — for
  each `msg.role === "system"`, push `typeof content === "string" ?
  content : extractTextContent(content, "\n")`. Non-array `messages`
  skips message processing entirely (no throw).
- Remaining messages filtered `role !== "system"`, then merged:
  `newRole = (role === "user" || role === "tool") ? "user" :
  "assistant"`. Consecutive same-role messages merge into one
  `{role, content: [blocks]}`.
- `tool_result` blocks force a flush and emit as their own
  `{role:"user", content:[toolResultBlocks...]}` message immediately;
  other blocks from the same source message start a new pending group.
- Assistant messages with non-empty array content get
  `cache_control:{type:"ephemeral"}` on the LAST block whose type ∈
  {text, tool_use, tool_result, image} — scanning from the end of the
  LAST assistant message only.

### getContentBlocksFromMessage

- `role === "tool"`: one `tool_result` block
  `{type:"tool_result", tool_use_id: msg.tool_call_id, content:
  convertToolResultContent(msg.content), is_error:
  resolveToolResultIsError(msg)}` — `is_error` always emitted (bool;
  true iff `source.is_error === true || source.status === "error"`).
- `role === "user"`: string content → single text block iff truthy;
  array → per-part: `text`+truthy `part.text` → text block;
  `tool_result` type → passthrough `buildToolResultBlock(part)`;
  `image_url` → **unguarded** `part.image_url.url` (null `image_url`
  throws `Cannot read properties of null`); `parseDataUri` hit → base64
  image; else `url.startsWith("http://"|"https://")` → url image
  (non-string url throws `url.startsWith is not a function`);
  `image`+truthy `source` → passthrough; `file`+truthy `part.file` →
  `parseDataUri(file.file_data)`, `mimeType === "application/pdf"` →
  document block, else dropped.
- `role === "assistant"`: array content → `text` parts (truthy text),
  `thinking` parts → `{type:"thinking", thinking, signature}` verbatim
  (cache_control NOT forwarded), `tool_use` passthrough; plus
  `msg.tool_calls[]` → `{type:"tool_use", id: tc.id, name:
  tc.function.name, input: safeParseJSON(tc.function.arguments,
  tc.function.arguments)}` for `tc.type === "function"`-ish entries —
  `safeParseJSON` returns the raw value on parse failure (NOT a
  fallback), so `arguments:"not json"` stays a string; `input_schema`
  not consulted. Invalid block types in assistant content are filtered
  against {text, tool_use, tool_result, image}.
- Any other role → no blocks.

### convertToolResultContent (tool-role array content)

Parts kept: `text` (truthy `part.text`), `image_url` guarded by
`part.image_url && part.image_url.url` BOTH truthy (falsy url silently
dropped — differs from the user-message branch which throws), `image`
with truthy `source`. Empty result → original `content` returned
unchanged (not `[]`).

### response_format → systemParts

Truthy `body.response_format`: `type === "json_schema"` AND
`json_schema?.schema` truthy → schema block
(`JSON.stringify(schema, null, 2)` embedded in the instruction);
`type === "json_object"` → fixed JSON instruction; `type === "text"` or
missing schema → nothing appended. Non-object `response_format` is read
but contributes nothing (its `.type` read may throw on null — guarded
by outer truthiness).

### system assembly

`systemParts` (system messages + response_format instructions, joined
`"\n"`) → `result.system = [
  {type:"text", text: CLAUDE_SYSTEM_PROMPT},
  {type:"text", text: systemText, cache_control:{type:"ephemeral",
  ttl:"1h"}}
]`; empty → `[claudeCodePrompt]` only.

### tools

Truthy `body.tools` AND `Array.isArray` → `result.tools = []`:
per tool, `tool.type` truthy and `!== "function"` → pushed verbatim
(built-ins like `web_search_20250305`); else `toolData = tool.function
?? tool` — BOTH shapes supported (bare `{name,...}` and
`{function:{...}}`; `function: null` falls back to `tool` via `??`),
`originalName = toolData.name`, `toolName = "" + originalName`,
`toolNameMap.set(toolName, originalName)` (Map last-wins on dup names),
push `{name: toolName, description: toolData.description || "",
input_schema: toolData.parameters || toolData.input_schema ||
{type:"object",properties:{},required:[]}}`. Non-array `tools` skipped
silently. Last tool gets `cache_control:{type:"ephemeral",ttl:"1h"}`
when `tools.length > 0`.

### tool_choice / _toolNameMap

Truthy `body.tool_choice` → `result.tool_choice =
convertOpenAIToolChoice(tc)`: `"auto"|"required"|"none"` →
`{type: <same>}`; `{type:"function",function:{name}}` →
`{type:"tool",name}`; `{type:"any"}` → `{type:"auto"}`;
`{type:"tool",name}` → `{type:"tool",name}`; other objects →
`{type:"auto"}`; other primitives → `{type:"auto"}`.
`toolNameMap.size > 0` → `result._toolNameMap = toolNameMap` (real Map —
crosses the wire as `$map`, revived by the adapter).

## Verification

- `rust-anything diff`: 515/515 recorded cases (61 throws), both
  exports.
- `parity-manual.mjs`: 65/65 vs staged oracle.
- `fuzz-parity.mjs`: 20000/20000.
- `gate`: all pass (size 1.6x).
- Consumer tests: openai-to-claude, openai-to-claude-tools-no-type,
  tool-result-image-url, file-block-routing, multimodal-drop-lock,
  openai-to-claude-response-tools — 32/33; the single failure
  (`openaiToClaudeResponse omits empty Read pages…`) is the response-side
  unit, catalogued in `tests/__baseline__/known-fails.txt`.
