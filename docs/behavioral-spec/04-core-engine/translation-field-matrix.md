# Translation Field Matrix — 9Router Core Engine (Part A)

Compact field-by-field map for the OpenAI ↔ Claude ↔ Gemini ↔ Responses
paths. `—` = not mapped. All citations are to files already read; see
`request-translation.md`, `response-translation.md`, `streaming-sse.md`,
`tool-calling.md` for full behavior entries.

## Request: scalar / sampling fields

| Client field | → OpenAI (hub) | → Claude | → Gemini | → Responses |
|---|---|---|---|---|
| `model` | `model` | `model` | `model` | `model` |
| `stream` | `stream` | `stream` | n/a (envelope has no stream; CLI variant always streams upstream) | forced `stream:true`, `store:false` |
| `temperature` | `temperature` | `temperature` | `generationConfig.temperature` (skipped on Gemini-4) | `temperature` |
| `top_p` | `top_p` | — | `generationConfig.topP` (skipped Gemini-4) | `top_p` |
| `top_k` | passthrough only | — | `generationConfig.topK` (skipped Gemini-4) | — |
| `max_tokens` | `max_tokens` | `max_tokens` via `adjustMaxTokens` + ceiling reconcile | `generationConfig.maxOutputTokens` | `max_output_tokens` |
| `max_completion_tokens` | passthrough | — | — | `max_output_tokens` |
| `max_output_tokens` | → `max_tokens` (responses→chat) | — | — | passthrough |
| `response_format` | passthrough | → system-prompt JSON instruction | — | — |
| `stop` / `seed` / `n` / `logit_bias` / `presence_penalty` / `frequency_penalty` / `logprobs` | passthrough (OpenAI target only) | — | — | — |
| `user` | passthrough | — | — | — |
| `service_tier` | passthrough | — | — | `service_tier` |
| `prompt_cache_key` | passthrough | — | — | `prompt_cache_key` |
| `stream_options` | passthrough | — | — | — |

## Request: messages / content

| Concept | OpenAI chat | Claude | Gemini | Responses API |
|---|---|---|---|---|
| System prompt | `role:"system"` message(s) | top-level `system[]` blocks (+ injected Claude Code prompt w/ 1h cache) | `systemInstruction{role:"user",parts:[{text}]}` (last system wins; single-msg system → user turn) | `instructions` string (first system/developer only; later dropped) |
| User text | `{role:"user",content:string\|parts}` | `{role:"user",content:[{type:"text"}]}` | `{role:"user",parts:[{text}]}` | `{type:"message",role:"user",content:[{type:"input_text"}]}` |
| Assistant text | `{role:"assistant",content}` | `{role:"assistant",content:[{type:"text"}]}` | `{role:"model",parts:[{text}]}` | `{type:"message",role:"assistant",content:[{type:"output_text"}]}` |
| Image (data URI) | `{type:"image_url",image_url:{url:"data:…"}}` | `{type:"image",source:{type:"base64",media_type,data}}` or `{type:"url"}` | `parts[].inlineData{mime_type,data}` | `{type:"input_image",image_url,detail}` |
| Image (remote URL) | `image_url` http(s) | `{type:"image",source:{type:"url"}}` (request) — DROPPED in claude→openai | `fileData{fileUri,mimeType}` | `input_image.image_url` or `file_id` |
| Audio | `input_audio`/`audio_url` | not mapped (dropped) | `inlineData` audio mime | — |
| File/PDF | `file` block → Claude `document` (PDF only) | `document` block | `inlineData`/`fileData` | `input_file` (stripped if no pdf cap) |
| Reasoning (request replay) | `reasoning_content`/`reasoning`/`reasoning_details` on assistant msgs | `thinking`/`redacted_thinking` blocks (signature-validated) | `{thought:true,text}` + `thoughtSignature` part | `reasoning` item w/ `summary[].text` + `encrypted_content` |
| Mid-conversation system | n/a | folded into user `<instructions>` (claude→openai) or adjacent user turn (passthrough) | → `systemInstruction` | dropped after first |

## Request: tools

| Concept | OpenAI chat | Claude | Gemini | Responses API |
|---|---|---|---|---|
| Tool decl | `tools:[{type:"function",function:{name,description,parameters,strict?}}]` | `tools:[{name,description,input_schema,type?}]` (+cache_control on last) | `tools:[{functionDeclarations:[{name,description,parameters}]}]` | `tools:[{type:"function",name,description,parameters,strict}]`; custom→function w/ `{input}` schema |
| Tool call (assistant) | `tool_calls:[{id,type:"function",function:{name,arguments:string}}]` | `content:[{type:"tool_use",id,name,input:object}]` | `parts:[{functionCall:{id?,name,args},thoughtSignature?}]` | `input:[{type:"function_call",call_id,name,arguments}]` |
| Tool result | `{role:"tool",tool_call_id,content}` | user msg `content:[{type:"tool_result",tool_use_id,content,is_error}]` | user turn `parts:[{functionResponse:{id?,name,response:{result}}}]` | `{type:"function_call_output",call_id,output:string}` |
| Tool choice | `"auto"/"none"/"required"/{type:"function",function:{name}}` | `{type:"auto"/"any"/"tool"/"none",name?}` | `toolConfig.functionCallingConfig.mode:"VALIDATED"` (envelope only) | not copied (dropped — see TC-007 Q) |
| Name rules | id `^[a-zA-Z0-9_-]+$` enforced | same id rule; name free-form (+`_ide` cloak) | name sanitized `[a-zA-Z_][\w.:\-]{0,63}`; id unique request-wide | call_id ≤64 chars; name ≤128 chars |

## Response: streaming chunk shapes (client-facing)

| Event | OpenAI chat SSE | Claude SSE | Gemini (non-stream JSON / stream parts) | Responses SSE |
|---|---|---|---|---|
| Start | `{role:"assistant"}` delta | `message_start` | first chunk w/ `responseId` | `response.created` + `response.in_progress` |
| Text delta | `choices[0].delta.content` | `content_block_delta{type:"text_delta"}` (event: content_block_delta) | `candidates[0].content.parts[].text` | `response.output_item.added`→`content_part.added`→`output_text.delta` |
| Reasoning delta | `delta.reasoning_content` | `content_block_delta{type:"thinking_delta"}` | `parts[].text` w/ `thought:true` (+thoughtSignature) | `reasoning_summary_text.delta` (item type `reasoning`) |
| Tool call start | `delta.tool_calls[{index,id,function:{name,arguments:""}}]` | `content_block_start{type:"tool_use"}` | `parts[].functionCall` (whole call at once) | `output_item.added{type:"function_call"/"custom_tool_call"}` |
| Tool args delta | `delta.tool_calls[{index,function:{arguments}}]` | `content_block_delta{type:"input_json_delta"}` (OpenAI→Claude: buffered, emitted once sanitized at finish) | n/a (args complete in functionCall) | `function_call_arguments.delta` / `custom_tool_call_input.delta` |
| Tool call end | (implicit) | `content_block_stop` | n/a | `function_call_arguments.done` + `output_item.done` |
| Finish | `choices[0].finish_reason` (+usage on finish/trailer chunk) | `message_delta{delta:{stop_reason},usage}` + `message_stop` | `candidate.finishReason` + `usageMetadata` | `response.completed{response:{status,output,usage}}` |
| Usage fields | `prompt_tokens,completion_tokens,total_tokens` (+`prompt_tokens_details.cached_tokens`, `completion_tokens_details.reasoning_tokens`) | `input_tokens,output_tokens` (+`cache_read_input_tokens`,`cache_creation_input_tokens`) | `promptTokenCount,candidatesTokenCount,thoughtsTokenCount,totalTokenCount,cachedContentTokenCount` | `input_tokens,output_tokens,total_tokens` (+`input_tokens_details.cached_tokens`,`output_tokens_details.reasoning_tokens`) |
| Error/abort | `data:{error}` + `data:[DONE]`; claude: `event:error` | `event:error` frame | — | `response.failed` + `[DONE]` |
| Stream end | `data: [DONE]` (NOT sent to gemini-family providers… wait — client side: `[DONE]` appended except when sourceFormat passthrough provider is gemini-family; for translate mode formatSSE emits per-item; `[DONE]` synthesized on `done` sentinel for responses passthrough only — see SS-003) | `message_stop` is last event | stream just ends | `response.completed` is terminal (no [DONE] needed; [DONE] also appended for responses passthrough) |

## Finish-reason mapping

| Upstream | → OpenAI finish_reason | OpenAI → Claude stop_reason |
|---|---|---|
| Claude | end_turn→stop, max_tokens→length, tool_use→tool_calls, stop_sequence→stop, refusal→content_filter | stop→end_turn, length→max_tokens, tool_calls→tool_use, content_filter→refusal, default→end_turn |
| Gemini | STOP→stop, MAX_TOKENS→length, SAFETY/RECITATION/BLOCKLIST/PROHIBITED_CONTENT→content_filter, MALFORMED_FUNCTION_CALL/UNEXPECTED_TOOL_CALL/OTHER→stop | — |
| OpenAI (default) | passthrough | per above |

## Fields deliberately dropped / normalized

- `developer` role → `system` on OpenAI target (`formats/openai.js:21`).
- Thinking/redacted_thinking/signature stripped on OpenAI target unless
  provider quirk `preserveCacheControl` keeps `cache_control`
  (`formats/openai.js:10-61`).
- `encrypted_content`/`reasoning_encrypted_content` stripped before
  upstream dispatch (`chatCore.js:53-62` `stripContinuityFields`).
- Claude `system` billing header lines stripped on claude→openai
  (`claude-to-openai.js:8-11`).
- Responses `input`,`instructions`,`include`,`prompt_cache_key`,`store`,
  `reasoning`,`client_metadata` deleted after conversion
  (`openai-responses.js:241-250`).
- `context_management` deleted for non-Anthropic Claude-transport
  providers; `output_config` per quirk (`formats/claude.js:497-509`).
- Gemini schema sanitizer strips ~60 unsupported JSON Schema keywords +
  `x-*` extensions, flattens anyOf/oneOf/allOf/type-arrays, converts
  const→enum, enum values→strings, ensures type/properties/items
  (`formats/gemini.js:8-44,157-530`).
