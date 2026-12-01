# openai-to-ollama-request — behavioral spec

Source: `js/9router/open-sse/translator/request/openai-to-ollama.js` (195 lines).
Port: `rust/openai-to-ollama` (RUST_PASS).
Registers OPENAI → OLLAMA (`reqFn` slot; response translator `null`).

## Contract

`openaiToOllamaRequest(model, body, stream)` → fresh result object
`{model, messages, stream, options?, tools?, tool_choice?}`. **Pure** — no
state, no mutation, no entropy. Deps inlined in the port: `parseDataUri`
(data-URI regex `^data:([^;]+);base64,([\s\S]+)$` → `{mimeType, base64}` or
null), `safeParseJSON` (non-string passthrough, fallback on parse error),
`ROLE`/`OPENAI_BLOCK` constants.

## Behavior

1. `result = {model, messages: normalizeMessages(body.messages), stream}`;
   `null`/`undefined` body throws `TypeError: Cannot read properties of
   null/undefined (reading 'messages')`. `options` object is created lazily —
   only when `temperature`/`max_tokens`/`top_p` is `!== undefined` (key order
   temperature → num_predict → top_p). `tools` copied when truthy AND
   `Array.isArray`; `tool_choice` copied when truthy.
2. **normalizeMessages** — non-array `messages` returns as-is (passthrough,
   incl. `undefined`). Two passes over the array:
   - **Pass 1**: `msg.role === "assistant" && msg.tool_calls` truthy →
     `for..of msg.tool_calls` (V8 `msg.tool_calls is not iterable` on
     non-iterables); `tc.id && tc.function?.name` truthy →
     `toolCallMap.set(tc.id, tc.function.name)` — Map, any key type.
   - **Pass 2** per message:
     - `role === "tool"`: `toolResult = normalizeContent(msg.content)`;
       falsy → `continue` (message skipped). `toolName =
       toolCallMap.get(msg.tool_call_id) || msg.name || "unknown_tool"`;
       push `{role:"tool", tool_name, content: toolResult}`.
     - `role === "assistant" && msg.tool_calls` truthy: `content =
       normalizeContent(msg.content) || ""`; `msg.tool_calls.map(tc =>
       ({type:"function", function:{index: tc.index || 0, name:
       tc.function?.name || "", arguments:
       typeof tc.function?.arguments === "string" ?
       safeParseJSON(tc.function.arguments || "{}", {}) :
       tc.function?.arguments || {}}}))`; push `{role:"assistant",
       content, tool_calls}`.
     - **Normal**: `role = msg.role`, `content = normalizeContent(...)`,
       `images = extractImagesFromContent(msg.content)`; skip when
       `!content && role !== "assistant"`; push `{role, content}` +
       `images` only when non-empty.
3. **normalizeContent**: string → as-is; array → filter
   `block && block.type === "text" && block.text` (truthy), map to
   `block.text`, `join("\n") || ""` — join ToString-coerces each part
   (numbers/bools/objects stringify); non-array/non-string → `""`.
4. **extractImagesFromContent**: non-array → `[]`. Per block:
   `!block || block.type !== "image_url"` → skip; `url =
   typeof block.image_url === "string" ? block.image_url :
   block.image_url?.url`; non-string or falsy → skip; `parseDataUri(url)`
   null → skip; else push `parsed.base64` (raw base64, no `data:` prefix).

## Wire notes

- Request-side pure unit: plain 3-arg contract, no staged
  `{response,state}` wrapper, no `entropy`.
- `safeParseJSON` preserves JS `JSON.parse` edge values (`1e999` →
  Infinity → `$num` marker; `null` → null; non-object parses like `"str"`,
  `[1,2]` pass through).
- `undefined`-valued result keys (e.g. `content: undefined` on tool
  messages) are emitted as `{"$undefined":true}` markers — revived by
  `revive.mjs` on the binary-wire path in the JS adapter.
- Adapter gates wire-unencodable args (functions, symbols, bigint, cycles)
  to `.openai-to-ollama.orig.js` (register-stripped copy of the source).

## Evidence

- `rust-anything diff`: **209/209** recorded cases match (26 throws).
- `parity-manual.mjs`: 30/30 vs staged `oracle.mjs`.
- `fuzz-parity.mjs`: **20000/20000**.
- `gate`: all pass except accepted `size` FAIL (13.0x — shared
  JS-semantics toolkit).
- Consumers: `unit/openai-to-ollama-malformed`, `unit/prefetch-images`,
  `unit/ollama-systemone` — 27/27 (`translator-request-normalization`
  4 fails are the known baseline, unrelated).
