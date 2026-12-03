# openai-to-gemini-request — OpenAI → Gemini / Gemini-CLI / Antigravity request

Unit: `js/9router/open-sse/translator/request/openai-to-gemini.js`
(original preserved as `.openai-to-gemini.orig.js`, 531 lines, three exports).
Port: `rust/openai-to-gemini-request` (crate `openai-to-gemini-request`).

Registers three translators (self-registration via `register()` in
`translator/index.js`):

- `OPENAI → GEMINI`: `openaiToGeminiRequest(model, body, stream, credentials=null)`
- `OPENAI → GEMINI_CLI`: registered lambda
  `(m,b,s,creds) => wrapInCloudCodeEnvelope(model, openaiToGeminiCLIRequest(m,b,s), creds)`
- `OPENAI → ANTIGRAVITY`: `openaiToAntigravityRequest(model, body, stream, credentials=null)`

## Contract

Production signature is `(model, body, stream, credentials)` — no entropy.
The staged/oracle contract adds a 5th arg `entropy` for determinism:

```
entropy = { now, uuids[], rands[], thoughtSigs{}, maxOutput }
```

- `now` → `Date.now()` inside `generateSessionId()` (`uuid + now`).
- `uuids` → consumed in call order by `nextUUID()`
  (`generateRequestId`/`generateUUID`/`generateProjectId`/`generateSessionId`);
  fallback `entropy.uuid` then real `crypto.randomUUID()` (Rust: rand-crate v4).
- `rands` → `Math.random()` picks in `generateProjectId()` (2 per envelope);
  fallback `0` → `adjectives[0]`/`nouns[0]`.
- `thoughtSigs` → pre-seeded bare-key entries for the
  `thoughtSignatureStore` synchronous memory layer (family=null ⇒ compatible
  with every model; TTL is real-time, always fresh in-call). The Rust port
  checks `${sessionId}:${id}` then bare `id`, same order as
  `getGeminiThoughtSignatureSync`.
- `maxOutput` → forwarded as `env.maxOutput` to the delegated
  `openaiToClaudeRequestForAntigravity` (capabilities crate unreachable:
  shared `rustAnythingWireInit` napi export collision). The JS adapter
  injects `getCapabilitiesForModel(null, model).maxOutput` only on the
  claude path — the same lookup the chained `openai-to-claude.js` adapter
  performs.

The JS adapter (`request/openai-to-gemini.js`) synthesizes entropy per call:
`now: Date.now()`, `uuids: []` (→ real randomUUID fallback), 8× `Math.random()`
rands, `thoughtSigs: snapshotGeminiThoughtSignatures(model)` (new store export
— family-filtered `{key: signature}` snapshot of the sync memory layer,
including `${sessionId}:${id}` keys verbatim), and `maxOutput` only when
`model.toLowerCase().includes("claude")`.

## Behavior

### openaiToGeminiBase (`.orig.js:77-312`)

`(model, body, stream, signature=DEFAULT_THINKING_AG_SIGNATURE, sessionId=null)`
→ `{model, contents:[], generationConfig:{}, safetySettings:DEFAULT_SAFETY_SETTINGS}`.

Evaluation order: `isGemini4Model(model)` sampling gate → `body.temperature`
→ `top_p` → `top_k` (`!== undefined`, null IS copied) → `max_tokens` →
`maxOutputTokens` (ungated) → `tcID2Name` map (assistant `tool_calls`,
`type==="function" && tc.id && tc.function?.name`) → `toolResponses` queues
(`role==="tool" && tool_call_id`, per-id FIFO — #4273) →
`toolResponseCursor` → `createToolCallIdUniquifier()` → messages loop →
tools → `normalizeGeminiContents(contents, model)`.

- `stream` is accepted but UNUSED by the base (parity with original).
- `generationConfig`: `temperature→temperature`, `top_p→topP`,
  `top_k→topK` only when `!isGemini4Model(model)`; `max_tokens→maxOutputTokens`
  always when `!== undefined`.
- `safetySettings` = `DEFAULT_SAFETY_SETTINGS` verbatim.
- System: `role==="system"` → `systemInstruction {role:"user",
  parts:[{text}]}` — `text` = string content or `extractTextContent(content)`;
  when `messages.length===1` a system message is treated as USER content
  instead (`.orig.js:143-148`).
- USER: `convertOpenAIContentToParts(content)` (formats/gemini.js):
  string → `[{text}]`; array items by `type`: `text`→text part,
  `image_url`→`image_url?.url?.startsWith("data:")` → inlineData
  (substring(5,commaIndex) mime, substring(comma+1) data; no comma → skip)
  else truthy url + `image_url.url.startsWith("http://"|"https://")` →
  fileData `{fileUri, mimeType: remoteImageMimeType(url)}`;
  `input_audio`→inlineData `audio/{format||"wav"}` (mp3→audio/mpeg);
  `audio_url`→same data:/http pattern as image_url;
  `file`→`file?.file_data?.startsWith("data:")` → inlineData.
  Errors: non-string truthy url reaching `.startsWith` →
  `TypeError: item.image_url?.url?.startsWith is not a function`
  (source-text callee, `?.` included); the http branch uses the
  non-optional `item.image_url.url.startsWith` message.
- ASSISTANT: `reasoning_content` truthy → `{thought:true,text}` +
  `{thoughtSignature: signature, text:""}`; truthy content →
  string passthrough or `extractTextContent` (non-empty text only);
  `tool_calls && Array.isArray` → per `tc` with `type==="function"`:
  - `args = tryParseJSON(tc.function?.arguments || "{}")` (concerns
    safeParseJSON → null on failure).
  - `cachedSig = tc.id ? getGeminiThoughtSignatureSync(tc.id, sessionId, model) : null`.
  - `callSig = cachedSig || (!firstFunctionCallSeen ? signature : undefined)`;
    `firstFunctionCallSeen` latches after the FIRST function-typed call.
  - `emitId = toolCallIdUniquifier.next(tc.id)` — uniquified across the
    whole history (#4532); signature lookup stays on ORIGINAL id (#4273).
  - `name = sanitizeGeminiFunctionName(tc.function.name)` — NON-optional
    read: `tc.function` null/undefined →
    `TypeError: Cannot read properties of (undefined|null) (reading 'name')`.
    `sanitizeGeminiFunctionName`: falsy → `"_unknown"`; `[^a-zA-Z0-9_.:\-]`→`_`;
    leading non `[a-zA-Z_]` → prepend `_`; truncate 64.
  - part `{functionCall:{id,name,args}}` + `thoughtSignature` when callSig
    truthy; pushed with role `model` when parts non-empty.
  - `toolCallIds` records `{origId, emitId, name: tc.function?.name}`.
  - Then `isIntermediate = i < len-1`; `hasActualResponses` = any call's
    origId has an unconsumed queued tool response. If either → per call:
    consume oldest `toolResponses[origId]` at `toolResponseCursor[origId]`
    (missing → `""`), `name = callName || tcID2Name[origId] ||
    origId.split("-").slice(0,-2).join("-") (len>2) || origId`,
    `parsedResp = tryParseJSON(resp)` → null→`{result:resp}`,
    non-object→`{result:parsedResp}`; emits user part
    `{functionResponse:{id:emitId, name:sanitize(name),
    response:{result:parsedResp}}}`.
- else (no tool_calls): parts non-empty → model content.

- Tools (`body.tools && Array.isArray && length>0`): per `t`, FIRST match:
  `t.name && t.input_schema` (bare/Claude shape) →
  `parameters = cleanJSONSchemaForAntigravity(structuredClone(t.input_schema || {type:"object",properties:{}}))`;
  else `t.type==="function" && t.function` →
  `parameters = cleanJSONSchemaForAntigravity(structuredClone(fn.parameters || {type:"object",properties:{}}))`;
  `name = sanitizeGeminiFunctionName(t.name ?? fn.name)`,
  `description = t.description || fn.description || ""`.
  `functionDeclarations.length>0` → `result.tools=[{functionDeclarations}]`.
- `normalizeGeminiContents(contents, model)` — formats/gemini.js: merges
  adjacent same-role, strips empty parts, Gemini-4 `moveFunctionResponsesLast`,
  `sanitizeFunctionResponsePayload` ($ref→_ref), initial/terminal user turn
  rules.

### openaiToGeminiRequest (`.orig.js:314-316`)

`openaiToGeminiBase(model, body, stream, DEFAULT_THINKING_AG_SIGNATURE,
credentials?._clientSessionId)` — raw result, no envelope.
`credentials?._clientSessionId` is the thoughtSig session namespace only.

### openaiToGeminiCLIRequest (`.orig.js:319-341`)

`openaiToGeminiBase(..., DEFAULT_THINKING_GEMINI_CLI_SIGNATURE,
credentials?._clientSessionId)` then a SECOND
`cleanJSONSchemaForAntigravity(fn.parameters)` pass over
`tools[0].functionDeclarations` (in-place; the cleaner is NOT idempotent —
empty objects get placeholder schemas on each pass, but pass-1 output is
already clean so it's normally a no-op). Returns the inner Gemini-CLI
request (NOT enveloped — the registered lambda adds the envelope).
NOTE: the Rust export `openaiToGeminiCLIRequest` implements the REGISTERED
behavior (inner + envelope), matching what the translator registry invokes;
the named JS export's inner-only shape is preserved only in `.orig.js`.

### wrapInCloudCodeEnvelope (`.orig.js:343-377`)

`{project, model, userAgent, requestId, request:{sessionId, contents,
systemInstruction, generationConfig, tools, safetySettings?(non-AG only),
toolConfig?}}`:

- `project = credentials?.projectId || generateProjectId()`
  (`${adj}-${noun}-${uuid.slice(0,5)}`, adj/noun via 2 Math.random picks).
- `userAgent`: `"antigravity"` when isAntigravity else `"gemini-cli"`.
- `requestId`: AG → `` `agent-${generateUUID()}` ``; CLI →
  `generateRequestId()` = `` `agent-${uuid}` `` (same shape).
- `sessionId = toNumericSessionId(credentials?._clientSessionId) ||
  (isAntigravity ? deriveSessionId(credentials?.email || credentials?.connectionId)
                  : generateSessionId())`.
  `toNumericSessionId`: trim; int-string → itself; else `"-"+sha256[:8]u64`.
  `deriveSessionId` = session-manager crate `rs()+Date.now()` — REAL random,
  unreachable in deterministic tests (credentials must carry a
  toNumericSessionId-accepted `_clientSessionId`); `generateSessionId` =
  `uuid + now` (entropy-backed).
- `safetySettings` copied only when `!isAntigravity`.
- `toolConfig.functionCallingConfig.mode="VALIDATED"` when
  `geminiCLI.tools?.length > 0`.
- `requestType` deliberately OMITTED (official client omits it; sending
  `"agent"` triggers 429 — comment `.orig.js:360-363`).

### wrapInCloudCodeEnvelopeForClaude (`.orig.js:379-511`)

Claude path of AG: `{project, model, userAgent:"antigravity",
requestId:"agent-"+uuid, request:{sessionId:
toNumericSessionId(_clientSessionId) || deriveSessionId(email||connectionId)
— ALWAYS deriveSessionId on miss (no generateSessionId fallback),
contents:[], generationConfig:{temperature: claudeRequest.temperature||1,
maxOutputTokens: claudeRequest.max_tokens||4096}}}`.

- `toolUseIdToName` map from `claudeRequest.messages[].content[]` blocks
  `type==="tool_use" && block.id && block.name`.
- Per message with ARRAY content: `firstToolUseSeen` latch; blocks:
  `text`→text part; `tool_use`→functionCall `{id (uniquified? NO —
  block.id passthrough), name, args:block.input}` + thoughtSignature via
  `getGeminiThoughtSignatureSync(block.id, credentials?._clientSessionId,
  model)`; `tool_result`→functionResponse `{id: tool_use_id→name map or
  fallback, name, response}`; thinking blocks → thought parts w/ signature.
  (Full block matrix ported verbatim in `src/port.rs` ~4050-4350.)
- `claudeRequest.system` (array of `{text}` blocks or string) →
  `systemInstruction {role:"user", parts:[{text}...]}` appended AFTER
  contents; `tools[]` (`name && input_schema`) →
  `functionDeclarations` with `cleanJSONSchemaForAntigravity(input_schema)`;
  `toolConfig` VALIDATED when declarations exist.
- `contents = normalizeGeminiContents(contents, model)` at the end.

### openaiToAntigravityRequest (`.orig.js:518-528`)

`isClaudeModel(model)` = `model.toLowerCase().includes("claude")` —
throws `model.toLowerCase is not a function` on number/object/array and
`Cannot read properties of (null|undefined) (reading 'toLowerCase')` on
nullish. Claude → `openaiToClaudeRequestForAntigravity(model, body, stream)`
(delegated: wireSafe → `openai-to-claude-request` crate port fn with
`env.maxOutput`; else `.orig` fallback) + `wrapInCloudCodeEnvelopeForClaude`.
Else → `openaiToGeminiCLIRequest(model, body, stream)` (inner, NO credentials
→ thoughtSig sessionId=null) + `wrapInCloudCodeEnvelope(..., true)`.

## Port notes / known divergences

- JSON wire cannot represent: `__proto__`/object-identity keys in the
  id→name/queue maps (ToPropertyKey/SameValueZero approximations used), and
  own-props that JS `cleanJSONSchemaForAntigravity.addPlaceholders` writes
  onto EMPTY ARRAYS (`Object.keys([])===0` → `type/properties/required`
  become array own-props; `JSON.stringify` drops them → port emits plain
  `[]`; wire-identical downstream). Documented in `src/port.rs` header.
- `index.cjs` binary-wire path is disabled: the crate depends on
  `openai-to-claude-request`, whose `napi-compat` dep chain drags in
  `max-tokens`' scaffold `rustAnythingWireInit`, which wins the duplicate
  napi export slot → this crate's wire buffers never register. JSON path
  (same port fns) is used; `guards` populated so `jsError` unwraps
  `TypeError:`-prefixed Rust errors into real JS errors.
- `deriveSessionId` is real-random by design — any input reaching it
  (AG envelope with missing/invalid `_clientSessionId`) is inherently
  non-deterministic and excluded from recorded/fuzz cases.
- `openaiToGeminiCLIRequest` named export now returns the registered
  (enveloped) shape; the inner-only shape survives only in `.orig.js`.
  No in-repo consumer imports the inner export (verified: only zed.js,
  openai-to-vertex.js, and tests import this module, all using
  `openaiToGeminiRequest`/`openaiToAntigravityRequest`).

## Verification

- `rust-anything record` (oracle.mjs — staged verbatim source + real
  sessionManager/capabilities/thoughtSignatureStore-sync deps): 104 cases,
  13 threw.
- `rust-anything diff`: **104/104 match**.
- `parity-manual.mjs`: **91/91** (hand-picked edge cases incl. throw paths).
- `fuzz-parity.mjs`: **20000/20000** (seeded PRNG; canon() strips
  non-index array props to compare wire form).
- `rust-anything gate`: **all pass** (fmt/clippy/test/unsafe/lockfile/
  ported/size/error-cases/panics/build/api/behavior) — must be invoked with
  an ABSOLUTE crate dir (rust-anything 2.1.0 `scratch_cwd` runs cargo from a
  temp dir; relative `--manifest-path` breaks — env quirk, not a code issue).
- JS consumers: gemini-contents-normalization, gemini-duplicate-tool-call-ids,
  antigravity-thought-signature-family, antigravity-billing-header-rewrite,
  zed-completions-wire, bugs-antigravity, bugs-gemini-cursor-commandcode —
  54 pass + 3 expected-fail; vertex-location, gemini-request-tool-results,
  gemini-schema-array-items-predicate, gemini-unknown-schema-fields,
  gemini-usage-projectid, thinking-unified — all pass.
  golden-url-header snapshot failures are PRE-EXISTING baseline drift
  (0.5.104→0.5.116 version + OS platform), unrelated.
