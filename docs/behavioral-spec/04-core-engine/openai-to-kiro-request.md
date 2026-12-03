# openai-to-kiro-request — behavioral spec

Source: `js/9router/open-sse/translator/request/openai-to-kiro.js`
(449 lines; JS original preserved as
`.openai-to-kiro.orig.js` for the adapter's wire-unsafe fallback).
Port: `rust/openai-to-kiro-request` (RUST_PASS).
Registers OPENAI → KIRO (`reqFn` slot).

## Contract

`openaiToKiroRequest(model, body, stream, credentials)` → payload
object `{conversationState:{chatTriggerType:"MANUAL",
conversationId, currentMessage:{userInputMessage:{content, modelId,
origin:"AI_EDITOR", images?, userInputMessageContext?}},
history:[…]}, profileArn?, additionalModelRequestFields?,
inferenceConfig?}` plus non-enumerable `_kiroUpstreamModel` and
optional `_toolNameMap` (real `Map`). Returns `null` when the
canonicalized conversation is still invalid.

The staged oracle/port contract adds a trailing `entropy` argument
`{now, uuid}` replacing the JS-side nondeterminism:

- `entropy.now` → `new Date().toISOString()` timestamp (ms epoch).
- `entropy.uuid` → `uuidv4()` seed for `toolUseId` generation
  (per-call counter: first call returns the seed verbatim, call n>1
  returns `` `${seed}-${n}` ``).

The JS adapter supplies `{now: Date.now(), uuid: randomUUID()}`.

Deps: `resolveKiroModelIntent`, `applyKiroThinkingOverride`,
`resolveKiroThinkingBudget`, `buildThinkingSystemPrefix`,
`KIRO_AGENTIC_SYSTEM_PROMPT`, `resolveDefaultProfileArn`,
`buildKiroAdditionalModelRequestFieldsForModel`,
`usesKiroNativeGptEffort` (kiroConstants subset inlined in the port);
`parseDataUri`/`canonicalizeKiroConversation`/
`normalizeKiroToolSpecs`/`kiroEmptyUserContent` via `concerns-rs`;
`resolveSessionIdentity` via `sessionmanager-rs`;
`applyKiroSessionReplay` via `kirosessionreplay-rs`.
`resolveContinuationId` is computed-but-unused in the source and is
skipped. `ROLE`/`OPENAI_BLOCK`/`CLAUDE_BLOCK`/`DEFAULT_IMAGE_MIME`
constants inlined.

## Behavior

1. `body.messages || []`, `body.tools || []`, `maxTokens = 32000`
   (constant), `temperature = body.temperature`, `topP = body.top_p`.
2. Model intent first: `resolveKiroModelIntent(model)` →
   `{upstream, agentic, thinkingOverride, model}`; thinking body =
   `applyKiroThinkingOverride(body, thinkingOverride)`;
   `thinkingBudget = resolveKiroThinkingBudget(thinkingBody,
   credentials?.rawHeaders, modelIntent.model)`;
   `additionalModelRequestFields =
   buildKiroAdditionalModelRequestFieldsForModel(thinkingBody,
   upstreamModel)`; `usesNativeGptEffort =
   usesKiroNativeGptEffort(thinkingBody, upstreamModel)`.
3. `normalizeKiroToolSpecs(tools)` → `{specs, nameMap}` (sanitized
   tool names; nameMap original→sanitized).
4. `convertMessages(messages, upstreamModel)` → `{history,
   currentMessage}`:
   - Roles: `system`/`tool` normalize to `user`; consecutive same-role
     messages merge via pending buffers (`pendingUserContent`,
     `pendingAssistantContent`, `pendingToolResults`,
     `pendingImages`); role change or tool-use boundary flushes.
   - User flush: `content = pendingUserContent.join("\n\n").trim() ||
     kiroEmptyUserContent(hasToolResults)`; `userInputMessage.modelId`
     starts `""`; `images` attached only when non-empty;
     `userInputMessageContext.toolResults` only when non-empty;
     becomes `currentMessage`.
   - Assistant flush: `content = join("\n\n").trim() || "..."` →
     `assistantResponseMessage`.
   - User content array parts: `type==="text" || c.text` →
     `textParts.push(c.text || "")` joined `"\n"`; `image_url` →
     `parseDataUri(url)` hit → `{format: mime.split("/")[1] || mime,
     source:{bytes: base64}}` into pendingImages; non-data
     `http(s)://` URL → text part `[Image: ${url}]`; claude `image`
     block with `source.type==="base64" && source.data` → image with
     `media_type || DEFAULT_IMAGE_MIME`.
   - `tool_result` blocks (claude shape) → pendingToolResults
     `{toolUseId: block.tool_use_id, status: is_error?"error":
     "success", content:[{text}]}` where text = array→`c.text||""`
     join `"\n"`, string→itself, else `""`.
   - `role==="tool"` messages → pendingToolResults `{toolUseId:
     msg.tool_call_id, status: is_error||status==="error" ? "error" :
     "success", content:[{text: string content or ""}]}` (does NOT
     also push user content).
   - Other user content truthy → pushed raw, or wrapped
     `<instructions>\n…\n</instructions>` when the ORIGINAL role was
     `system`.
   - Assistant: array content → text blocks (`type==="text"`) joined
     `"\n"` then `.trim()`; claude `tool_use` blocks collected;
     string content → `.trim()`; `msg.tool_calls` non-empty
     OVERWRITES toolUses. Text pushed when truthy. Tool uses →
     `flushPending()` then attach `toolUses` to the LAST history
     entry's `assistantResponseMessage` (only if it exists):
     `tc.function` → `{toolUseId: tc.id || uuid(), name:
     tc.function.name, input: safeJSONParse(tc.function.arguments,
     {})}`; else `{toolUseId: tc.id || uuid(), name: tc.name, input:
     tc.input || {}}`. `currentRole = null` after.
   - `safeJSONParse(str, fallback)`: non-string → `str ?? fallback`;
     string → `JSON.parse` or fallback on throw (faithful parse).
5. After loop: final flush; scan history BACKWARD for last
   `userInputMessage` → splice out as `currentMessage` (trailing
   assistant messages stay in history). History cleanup: delete empty
   `userInputMessageContext`; `modelId` falsy → set to model. Merge
   consecutive `userInputMessage` entries: `content += "\n\n" +
   current.content`; merge context `toolResults`/`tools` arrays
   (context object adopted wholesale when prev has none).
   `currentMessage` null → minimal `{userInputMessage:{content:"",
   modelId}}`.
6. `profileArn`: `authMethod ∈ {api_key, idc, external_idp}` →
   `providerSpecificData.profileArn || ""` (never the shared default);
   else `profileArn || resolveDefaultProfileArn(authMethod)`.
   `payload.profileArn` set only when truthy.
7. `systemPrompt` = `[thinkingBudget!==null && !usesNativeGptEffort ?
   buildThinkingSystemPrefix(budget) : nothing, agentic ?
   KIRO_AGENTIC_SYSTEM_PROMPT : nothing].filter(Boolean).join("\n\n")`.
   `currentTimeContext = "[Context: Current time is " +
   entropy.now→toISOString + "]"`; `contentPrefix =
   [systemPrompt, currentTimeContext].filter(Boolean).join("\n\n")`.
   NOTE: `systemPrompt` travels inside the first user turn via the
   session-replay `contentPrefix` mechanism — a top-level
   `systemPrompt` key is NEVER emitted (CodeWhisperer rejects it).
8. `sessionIdentity = resolveSessionIdentity({headers:
   credentials?.rawHeaders, body, connectionId:
   credentials?.connectionId, scope:"kiro"})` → `conversationId`.
   (`resolveContinuationId` result unused upstream.)
9. `applyKiroSessionReplay({conversationId, connectionId,
   modelId: upstreamModel, systemPrompt, contentPrefix,
   currentContentPrefix: currentTimeContext, history, currentMessage})`
   → `{history, currentMessage}` (msg0 freeze/replay store via
   `kirosessionreplay-rs`).
10. `canonicalizeKiroConversation({history, currentMessage, modelId:
    upstreamModel, toolSpecs, nameMap})` → `{history, currentMessage,
    valid, errors}`; on `!valid` → `console.error` taxonomy line and
    return `null` (second-chance repair already ran inside).
11. Payload: `conversationState.currentMessage.userInputMessage`
    rebuilt as `{content: replayCurrent.content || "", modelId:
    upstreamModel, origin:"AI_EDITOR", images (only length>0),
    userInputMessageContext (only when present)}`;
    `history: canonical.history`.
12. `inferenceConfig` created iff `maxTokens || temperature !==
    undefined || topP !== undefined`; keys `maxTokens` (32000 always
    truthy → always present), `temperature` (`!== undefined` — null
    INCLUDED), `topP` (`!== undefined`).
13. `__kiroUpstreamModel` staged enumerable marker → adapter converts
    to non-enumerable `_kiroUpstreamModel` (value `upstreamModel`,
    `writable:false, configurable:false` — matching original
    `defineProperty`).
14. `_toolNameMap`: reverse of nameMap — `sanitized → original` for
    entries where `original !== sanitized`; real `Map` via `$map`
    marker; set only when `size > 0`.

## Verification

- `diff`: **202/202** recorded cases match.
- `parity-manual`: **95/95** vs staged `oracle.mjs`.
- `fuzz-parity`: **20000/20000** seeded fuzz vs oracle (fuzz caught a
  double-`userInputMessage` nesting bug in test code — fixed).
- `gate`: **all pass** (fmt, clippy, cargo test, unsafe, lockfile,
  ported, size 0.1x, error cases, panics, build, api, behavior).
- Consumer tests (`js/9router/tests`): all kiro request-path suites
  pass — `kiro-conversation-canonicalization`,
  `kiro-minimal-wire-payload`, `kiro-model-normalization`,
  `kiro-thinking-strip`, `kiro-tool-result-placeholder`,
  `kiro-usage-and-tool-integrity`, `kiro-image-forwarding`,
  `kiro-model-slots`, `kiro-api-key-endpoint-routing`,
  `kiro-claude-opus-5-5`, `kiro-nonstream-error`,
  `kiro-profile-arn`, `kiro-terminal-integrity` — **127+ tests, all
  green**. Remaining failures in the wider run are pre-existing:
  `translator-request-normalization` (4, catalogued known-fails),
  `openai-to-claude` "omits empty Read pages" (catalogued
  known-fail), `kiro-external-idp` token-refresh (live-network
  ECONNRESET, unrelated).

## Adapter notes

- `wireSafe` gates bigint/function/symbol, cycles, and non-plain
  objects (custom `toString`/`valueOf`, e.g. a session-id object)
  to `.orig`.
- Result runs through shared `revive.mjs` (`$undefined`/`$map`
  markers on the binary-wire path — `_toolNameMap` becomes a real
  `Map`).
- `__kiroUpstreamModel` → non-enumerable `_kiroUpstreamModel`
  conversion happens in the adapter (wire form must stay
  enumerable).
- Dep crates `session-manager` and `kiro-session-replay` gained a
  `napi-compat` cargo feature gating their own `#[napi]` bridge
  exports (incl. `rustAnythingWireInit`) so linking them into this
  cdylib does not collide with the top-level crate's N-API surface.
