# gemini-to-openai-request — behavioral spec

Source: `js/9router/open-sse/translator/request/gemini-to-openai.js` (157 lines).
Port: `rust/gemini-to-openai-request` (RUST_PASS).
Registers GEMINI → OPENAI **and** GEMINI_CLI → OPENAI (same fn, `reqFn` slot;
response translator is `null`).

## Contract

`geminiToOpenAIRequest(model, body, stream)` → a fresh
`{model, messages, stream, ...}` object. **Pure** — no state, no mutation of
`body`, no entropy (`Date.now`/random). First request-side port; the staged
oracle is a plain 3-arg call (no `{response,state}` wrapper).

## Behavior

1. Result skeleton: `{model, messages: [], stream}` — `stream` passed through
   verbatim (any type).
2. **generationConfig** (truthy): `config = body.generationConfig`.
   - `config.maxOutputTokens` truthy → `result.max_tokens =
     adjustMaxTokens({max_tokens: config.maxOutputTokens, tools:
     body.tools})` — delegated to the ported `max-tokens` crate via the JS
     adapter; ceiling default 64000, min 32000 when tools non-empty,
     `thinking.budget_tokens + 1024` rule. `tempBody` is a fresh object;
     `body.tools` is only read.
   - `config.temperature !== undefined` → `result.temperature` (strict
     undefined check — `null` passes through).
   - `config.topP !== undefined` → `result.top_p`.
3. **systemInstruction** (truthy) → `extractGeminiText`: string → itself;
   `parts` truthy AND `Array.isArray` → `parts.map(p => p.text || "").join("")`
   (`.map`/`.join` on non-array never reached; `p.text || ""` keeps last
   falsy operand semantics via `g_or`); else `""`. Truthy text →
   `{role:"system", content}` pushed FIRST (before contents messages).
4. **contents** — `body.contents && Array.isArray(body.contents)` → for each
   `content`, `convertGeminiContent`; falsy → skip; array → `push(...)` spread;
   object → `push`.
5. **convertGeminiContent(content)**:
   - `role = content.role === "user" ? "user" : "assistant"` (GEMINI_ROLE.USER
     strict ===; everything else assistant — used only in the parts-only
     message branch).
   - `!content.parts || !Array.isArray(content.parts)` → `null`.
   - Per part (all four checks independent, can all fire on one part):
     - `part.text !== undefined` → push `{type:"text", text: part.text}`
       (null passes through; only strict-undefined excluded).
     - `part.inlineData` truthy → `{type:"image_url", image_url:{url:
       encodeDataUri(inlineData.mimeType, inlineData.data)}}` →
       `data:${mime};base64,${data}`.
     - `part.functionCall` truthy → toolCalls entry `{id: fc.id ||
       `call_${fc.name}`, type:"function", function:{name: fc.name,
       arguments: JSON.stringify(fc.args || {})}}` — faithful stringify
       (BigInt/circular throw).
     - `part.functionResponse` truthy → toolResults entry `{role:"tool",
       tool_call_id: fr.id || `call_${fr.name}`, content:
       JSON.stringify(fr.response?.result || fr.response || {})}` —
       optional-chained `.result` read; `||` chain returns last operand.
   - Message assembly: `toolCalls.length > 0` → `{role:"assistant"}` +
     `content` ONLY if parts non-empty (`parts.length===1 ? parts[0].text :
     parts` — `parts[0].text` is `undefined` for image_url parts, key still
     emitted) + `tool_calls`. Else `parts.length > 0` → `{role, content:
     collapseTextParts(parts)}` (single TEXT part → `.text` string; else
     array). Else `message = null`.
   - `toolResults.length > 0` → return `[...toolResults, message]` if message
     else `toolResults` (results ALWAYS precede co-located message).
6. **tools** — `body.tools && Array.isArray(body.tools)` → `result.tools = []`
   then per `tool`: `tool.functionDeclarations` truthy → `for..of` — the ONLY
   unguarded iterable in the file: strings iterate code points, Map/Set
   markers iterate entries/items, anything else throws
   `TypeError: tool.functionDeclarations is not iterable` (V8 prints the
   source text of the iterated expression). Each `func` →
   `{type:"function", function:{name: func.name, description: func.description
   || "", parameters: func.parameters || {type:"object",properties:{}}}}`.
   `body.tools`/`contents`/`parts` loops are all `Array.isArray`-guarded so
   non-arrays skip silently (no iteration, no throw).

## Wire/adapter notes

- index.cjs wire-encodes args; port emits `$undefined`/`$num` markers for
  e.g. `func.name`/`part.text` undefined reads — adapter runs `revive()` on
  the result (binary-wire path has no marker decoder).
- `wireSafe` gate delegates functions/symbols/bigint/circular/proto-less
  objects to `.gemini-to-openai.orig.js` (function-only copy, register
  stripped; wrapper re-registers both formats).
