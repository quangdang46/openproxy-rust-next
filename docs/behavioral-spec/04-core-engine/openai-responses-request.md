# openai-responses-request — behavioral spec

Source: `js/9router/open-sse/translator/request/openai-responses.js`
(467 lines). Port: `rust/openai-responses-request` (RUST_PASS).
Two exports, both request-direction:

- `openaiResponsesToOpenAIRequest(model, body, stream, credentials)` —
  Responses API → Chat Completions (`register(OPENAI_RESPONSES, OPENAI)`).
- `openaiToOpenAIResponsesRequest(model, body, stream, credentials)` —
  Chat Completions → Responses API (`register(OPENAI, OPENAI_RESPONSES)`).

Staged contract: `(model, body, stream, credentials, entropy) -> result`;
`entropy.now` replaces the only `Date.now()` (inside `clampResponsesCallId`).

## Shared deps

The four `formats/responsesApi.js` helpers are reproduced faithfully —
`wireSafe` gate → `responsesapi-rs` port fns with injected `now`, else the
preserved `.responsesApi.orig.js` logic (ported as `orr_orig_*`):
`normalizeResponsesInput`, `clampResponsesCallId` (64-char cap, `call_<now>_<seq>`
fallback ids via a process-wide sequence), `coerceResponsesArguments`,
`coerceResponsesOutput`. On the wire, non-wireSafe helper args arrive as
`$bigint`/`$date`/`$map`/`$set`/`$bytes`/`$buffer` markers; `orr_wire_safe`
mirrors the JS `wireSafe` prototype check on marker values.

## Direction A — Responses → Chat

1. `if (!body.input) return body` (read throws on null/undefined body).
2. `result = {...body}`; `result.messages = []`; truthy `body.instructions`
   → leading `{role:"system"}` message.
3. `inputItems = normalizeResponsesInput(body.input)`; falsy → return body.
4. Per item, `itemType = item.type || (item.role ? "message" : null)`:
   - **message**: flush pending assistant msg, flush pending tool results,
     map content parts (`input_text`/`output_text`→`text`,
     `input_image`→`image_url` with `image_url||file_id||""` +
     `detail||"auto"`, others verbatim); assistant msgs get buffered
     reasoning attached (`reasoning_content`/`encrypted_content` keys only
     when non-empty) then buffers cleared — non-assistant msgs clear them.
   - **function_call / custom_tool_call**: lazily create
     `currentAssistantMsg = {role:"assistant", content:null, tool_calls:[]}`
     + attach pending reasoning; skip blank/non-string names (AFTER the
     assistant msg is created); `custom_tool_call` adds name to
     `customToolNames` (Set, insertion order) and wraps input as
     `{input: string-or-JSON.stringify(input ?? "")}`; arguments =
     `typeof toolInput === "string" ? toolInput : JSON.stringify(toolInput ?? {})`.
   - **function_call_output / custom_tool_call_output**: flush assistant,
     flush pending results, then push the tool message **directly** to
     `result.messages` ("Add tool result immediately" — `pendingToolResults`
     is vestigial, never appended to).
   - **additional_tools**: `Array.isArray(item.tools)` → append to extras.
   - **reasoning**: buffer summary/content text (`"\n"`-joined) +
     string `encrypted_content`; `continue`.
5. Tools conversion over `[...(body.tools array), ...additionalTools]`:
   `tool.function` truthy → passthrough; else require non-blank string
   `name`; `type==="custom"` → function wrapper with `input` string schema
   and description `[String(description||""), formatHint].filter(Boolean)
   .join("\n\n")`; other named → function tool with
   `normalizeToolParameters` (`{type:"object",properties:{}}` when falsy;
   adds `properties:{}` when type==="object" and missing). `.filter(Boolean)`
   drops skipped. `_customToolNames` set only when non-empty.
6. Cleanup: `max_output_tokens !== undefined` → fill `max_tokens` when
   undefined then delete; delete `input`/`instructions`/`include`/
   `prompt_cache_key`/`store`; `typeof reasoning?.effort === "string"` →
   `reasoning_effort`; delete `reasoning`/`client_metadata`.

## Direction B — Chat → Responses

1. `body.input` truthy → passthrough: `{...body, model, stream:true}`;
   `max_output_tokens` filled from `max_completion_tokens ?? max_tokens`
   when undefined; delete `max_tokens`/`max_completion_tokens`.
2. Else `result = {model, input:[], stream:true, store:false}`;
   `messages = body.messages || []` iterated (string iterates chars,
   non-iterable throws).
3. `system`/`developer` → first only, `instructions =
   extractInstructionsText(content)` (string, or array map
   `c?.text`/`c?.content` strings joined `"\n"`, else `""`); skipped from input.
4. `user`/`assistant`: assistant first emits `buildReasoningInputItem`
   (encrypted from `encrypted_content`/`reasoning_encrypted_content`/
   `reasoning?.encrypted_content`; summary from `reasoning_content` /
   `reasoning` string / `reasoning_details[].text|content`; null when both
   empty). Content: string → single part; array → map (`text`→contentType,
   `image_url`→`input_image` with url unwrap + `detail||"auto"`,
   `input_image`→verbatim, else text = `c.text || c.content ||
   JSON.stringify(c)` re-stringified when non-string); non-empty only.
   Then `tool_calls` (assistant only): `tc.function?.name` — the `?.`
   guards `.name` only, `tc.function` throws on null/undefined `tc`;
   blank names skipped; emits `function_call` with
   `call_id: clampResponsesCallId(tc.id)`, `name.slice(0,128)` (UTF-16),
   `arguments: coerceResponsesArguments(tc.function?.arguments)`.
   `tool` role → `function_call_output` with clamped `tool_call_id` and
   `coerceResponsesOutput(content)`. Other roles ignored.
5. `!hasSystemMessage` → `instructions: ""`.
6. Tools: `body.tools && Array.isArray` → `type==="function"` entries
   normalized (name trim-check, `slice(0,128)`, `String(description||"")`,
   `normalizeToolParameters`, `strict`); other entries passthrough;
   `.filter(Boolean)`.
7. Passthrough in JS assignment order: `temperature`, `max_output_tokens`
   (precedence `max_output_tokens ?? max_completion_tokens ?? max_tokens`),
   `top_p`, `reasoning`, `reasoning_effort` → overwrites `reasoning` with
   `{effort, summary:"auto"}`, `service_tier`, `prompt_cache_key`.

## Port notes

- Key-order fidelity matters: `{...body}` spread preserves body key order;
  `result.messages = []` replaces in place; direction-B passthrough fields
  assign in source order (`reasoning_effort` overwrites `reasoning` at its
  position).
- `JSON.stringify` returning `undefined` (undefined/function input) is
  preserved as the `$undefined` marker, matching JS object-literal
  `key: undefined`.
- `Set` semantics for `customToolNames` → insertion-ordered dedup Vec.
- V8 error fidelity from recorded throws: `Cannot read properties of
  null/undefined (reading 'X')`, `X is not iterable`, `Do not know how to
  serialize a BigInt`.
- Consumer tests: openai-responses-{custom-tools,multiturn,nonstream,
  empty-toolcalls,completed-usage,completion-watchdog,terminal-event,
  usage-completed,usage-pivot} + responses-{parallel-tool-calls,
  prompt-cache-key-3216,completed-output} + golden-request — 63/63.
