# antigravity-to-openai-request — behavioral spec

Source: `js/9router/open-sse/translator/request/antigravity-to-openai.js`
(242 lines).
Port: `rust/antigravity-to-openai-request` (RUST_PASS).
Registers ANTIGRAVITY → OPENAI (`reqFn` slot; response translator `null`).

## Contract

`antigravityToOpenAIRequest(model, body, stream)` → fresh result object
`{model, messages, stream, max_tokens?, temperature?, top_p?, top_k?,
reasoning_effort?, tools?}`. **Pure** — no state, no mutation, no entropy.

Antigravity body shape: `{project, model, userAgent, requestType,
requestId, request: {contents, systemInstruction, tools, toolConfig,
generationConfig, sessionId}}` — but `body.request || body` means a bare
Gemini-style body also works.

Deps inlined in the port: `adjustMaxTokens` (+64000/32000 constants),
`encodeDataUri`, `collapseTextParts`, `budgetToEffort`,
`ROLE`/`GEMINI_ROLE`/`OPENAI_BLOCK` constants.

## Behavior

1. `req = body.request || body` — `null`/`undefined` body throws
   `TypeError: Cannot read properties of null/undefined (reading
   'request')`.
2. **generationConfig** (truthy): `maxOutputTokens` truthy →
   `max_tokens = adjustMaxTokens({max_tokens: <value>, tools: req.tools})`
   (tempBody never carries `thinking`); `temperature`/`topP`/`topK` copied
   when `!== undefined` (null IS copied); `thinkingConfig` truthy →
   `reasoning_effort = budgetToEffort(thinkingBudget || 0)` when effort
   truthy (`null` → skipped).
   - `adjustMaxTokens`: `max_tokens || 64000`; non-empty `tools` array &&
     `< 32000` → 32000; `thinking?.budget_tokens` truthy && `<=` →
     `budget + 1024`; clamp `> 64000` → 64000. Relational comparisons are
     JS Abstract Relational Comparison — **BigInt-aware** (mathematical
     compare; mixed BigInt/String → `StringToBigInt`, SyntaxError on
     non-integer strings).
   - `budgetToEffort`: `!budget || budget <= 0` → null; else
     `Number(budget)` (**Number() ctor — BigInt converts**, unlike
     ToNumber) `<=2048` → `"low"`, `<=16384` → `"medium"`, else `"high"`.
3. **systemInstruction** (truthy) → `extractText`: string → as-is;
   `.parts` array → `parts.map(p => p.text || "").join("")` (null part
   throws reading `'text'`); else `""`. Truthy result → prepend
   `{role:"system", content}`.
4. **contents** (`req.contents && Array.isArray`): `convertContent` per
   entry; truthy result → array → spread-push, else push.
   - `convertContent`: `role` = `"model"`→`"assistant"`, `"user"`→`"user"`,
     else raw `content.role`. `!content.parts || !Array.isArray` → null.
     Per part (a part can contribute multiple outputs — no continues
     after the text checks):
     - `part.thought === true && part.text` truthy →
       `reasoningContent += part.text` (ToString concat), continue.
     - `part.thoughtSignature` truthy && `part.text !== undefined` →
       truthy text pushes `{type:"text",text}`; continue either way.
     - `part.text !== undefined && part.text !== ""` → push text part —
       **strict `!== ""` excludes only the empty string**; `0`, `false`,
       `null`, objects are all pushed.
     - `part.inlineData` truthy → push
       `{type:"image_url", image_url:{url: encodeDataUri(mimeType,data)}}`.
     - `part.functionCall` truthy → `toolCalls.push({id:
       fc.id || \`call_${fc.name}\`, type:"function", function:{name:
       fc.name, arguments: JSON.stringify(fc.args || {})}})`.
     - `part.functionResponse` truthy → `toolResults.push({role:"tool",
       tool_call_id: fr.id || \`call_${fr.name}\`, content:
       JSON.stringify(fr.response?.result || fr.response || {})})`.
   - Return branches: toolResults>0 → `[...toolResults, assistantMsg?]`
     (assistantMsg only when toolCalls/textParts/reasoning present);
     toolCalls>0 → assistant msg; textParts>0 || reasoning → `{role}` msg;
     else null. `content = collapseTextParts(textParts)` (single text
     part → raw `.text`, any type; else the parts array);
     `reasoning_content` only when non-empty.
5. **tools** (`req.tools && Array.isArray`): `result.tools = []`; per
   tool, `tool.functionDeclarations` truthy → **unguarded `for..of`**
   (truthy non-iterables throw `TypeError:
   tool.functionDeclarations is not iterable`; strings iterate code
   points) → push `{type:"function", function:{name: func.name,
   description: func.description || "", parameters:
   normalizeSchemaTypes(func.parameters) || {type:"object",
   properties:{}}}}`.
   - `normalizeSchemaTypes`: non-object/falsy → as-is; clone (array →
     element copy, object → own-prop copy — **marker-faithful spread:
     Map/Set/Date → `{}`, typed arrays → index-props object**);
     `type` string → `toLowerCase()`; `delete enumDescriptions`;
     `properties` truthy → `Object.entries` → recurse each value into a
     fresh object (`"__proto__"` key skipped — JS assignment mutates the
     prototype, never creates an own prop); `items` truthy → recurse.

## Wire notes

- Request-side pure unit: plain 3-arg contract, no staged wrapper, no
  entropy.
- `JSON.stringify` args/results preserve lone-surrogate fidelity via
  `$utf16`; `undefined` results emit `{"$undefined":true}` markers —
  revived by `revive.mjs` on the binary-wire path.
- **BigInt**: relational comparisons are mathematical (exact decimal
  compare for bigint↔bigint, i128/floor-trick for bigint↔f64); the
  adapter's `wireSafe` rejects bigint inputs → `.orig` (the port still
  handles `$bigint` markers from the JSON path).
- Marker-typed schema inputs (`$map`/`$set`/`$date`/`$bytes`) get
  JS-faithful spread/entries treatment inside `normalizeSchemaTypes`.
- Adapter gates wire-unencodable args (functions, symbols, cycles,
  bigint) to `.antigravity-to-openai.orig.js`.

## Evidence

- `rust-anything diff`: **211/211** recorded cases match (33 throws).
- `parity-manual.mjs`: 41/41 vs staged `oracle.mjs`.
- `fuzz-parity.mjs`: **20000/20000** (caught + fixed the BigInt
  relational divergence: `10n < 32000` → true, `Number(10n)` → 10).
- `gate`: all pass except accepted `size` FAIL (9.2x — shared
  JS-semantics toolkit).
- Consumers: `bugs-antigravity` + `thinking-unified` +
  `antigravity-cache` + `antigravity-billing-header-rewrite` 84 pass +
  `golden-request` + `format-roundtrip` 12/12.
