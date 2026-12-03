# claude-to-kiro-request — behavioral spec

Source: `js/9router/open-sse/translator/request/claude-to-kiro.js`
(366 lines; JS original preserved as
`.claude-to-kiro.orig.js` for the adapter's wire-unsafe fallback).
Port: `rust/claude-to-kiro-request` (RUST_PASS).
Registers CLAUDE → KIRO (`reqFn` slot) — the DIRECT `claude:kiro`
route; it is NOT reached through the claude→openai→kiro pivot.

## Contract

`claudeToKiroRequest(model, body, stream, credentials)` → payload
object `{conversationState:{chatTriggerType:"MANUAL",
conversationId, currentMessage:{userInputMessage:{content, modelId,
origin:"AI_EDITOR", images?, userInputMessageContext?}},
history:[…]}, profileArn?, additionalModelRequestFields?,
inferenceConfig?}` plus non-enumerable `_kiroUpstreamModel` and
optional `_toolNameMap` (real `Map`). Returns `null` when the
canonicalized conversation is still invalid.

The staged oracle/port contract adds a trailing `entropy` argument
`{now}` replacing the JS-side nondeterminism:

- `entropy.now` → `new Date(entropy.now).toISOString()` timestamp
  (ms epoch). This is the ONLY entropy the source reads — no uuid
  (unlike openai→kiro, toolUseIds come from the client blocks).

The JS adapter supplies `{now: Date.now()}`. `stream` is accepted
but unused by the source.

Deps: `resolveKiroModelIntent`, `applyKiroThinkingOverride`,
`resolveKiroThinkingBudget`, `buildThinkingSystemPrefix`,
`KIRO_AGENTIC_SYSTEM_PROMPT`, `resolveDefaultProfileArn`,
`buildKiroAdditionalModelRequestFieldsForModel`,
`usesKiroNativeGptEffort` (kiroConstants subset inlined in the
port); `canonicalizeKiroConversation`/`normalizeKiroToolSpecs`/
`kiroEmptyUserContent` via `concerns-rs`;
`resolveSessionIdentity`/`resolveContinuationId` via
`sessionmanager-rs`; `applyKiroSessionReplay` via
`kirosessionreplay-rs`. `DEFAULT_IMAGE_MIME`, `ROLE`, `CLAUDE_BLOCK`
inlined.

## Behavior

1. `messages = Array.isArray(body.messages) ? body.messages : []`,
   `tools = Array.isArray(body.tools) ? body.tools : []`,
   `maxTokens = body.max_tokens || 32000` (falsy → 32000),
   `temperature = body.temperature`, `topP = body.top_p`.
   (`body` itself is dereferenced — `null`/`undefined` body throws a
   TypeError on both sides.)
2. Model intent first: `resolveKiroModelIntent(model)` →
   `{upstream, agentic, thinkingOverride, model}`;
   `thinkingBody = applyKiroThinkingOverride(body,
   thinkingOverride)`; `thinkingBudget =
   resolveKiroThinkingBudget(thinkingBody,
   credentials?.rawHeaders, modelIntent.model)`;
   `additionalModelRequestFields =
   buildKiroAdditionalModelRequestFieldsForModel(thinkingBody,
   upstreamModel)`; `usesNativeGptEffort =
   usesKiroNativeGptEffort(thinkingBody, upstreamModel)`.
3. `normalizeKiroToolSpecs(tools)` → `{specs, nameMap}`.
4. `convertClaudeMessagesToKiro(messages, upstreamModel)` →
   `{history, currentMessage}` — Claude block format, NOT the
   OpenAI pivot:
   - Roles: only `user` and `assistant` produce content; any other
     role value (incl. `system`/`tool`/`developer`/non-strings)
     still becomes `currentRole` and triggers a flush of pending
     buffers but contributes no blocks itself.
   - Pending buffers per role run: `pendingUserContent` (strings),
     `pendingAssistantContent` (strings), `pendingToolResults`,
     `pendingImages`. Role change flushes; an assistant message
     containing `tool_use` blocks flushes THEN attaches `toolUses`
     to the last history `assistantResponseMessage` and resets
     `currentRole = null`.
   - User flush: `content = pendingUserContent.join("\n\n").trim()
     || kiroEmptyUserContent(hasToolResults)`; `images` attached
     only when non-empty; `userInputMessageContext.toolResults`
     only when non-empty; becomes `currentMessage`.
   - Assistant flush: `content = join("\n\n").trim() || "..."` →
     `assistantResponseMessage`.
   - User content string → pushed verbatim. Content array blocks:
     - `type==="text"` → `pendingUserContent.push(block.text)`
       (undefined text pushes undefined — join coerces).
     - `type==="image" && source?.type==="base64"` →
       `pendingImages.push({format: (media_type||
       DEFAULT_IMAGE_MIME).split("/")[1] || media_type,
       source:{bytes: source.data}})`; url/other sources skipped.
     - `type==="tool_result"` → `pendingToolResults.push(
       {toolUseId: block.tool_use_id, status: block.is_error ?
       "error" : "success", content:[{text: resultContent}]})`.
       `resultContent`: string content → itself; array content →
       collects base64 `image` sub-blocks into pendingImages
       (same format rule), text = sub-blocks `type==="text"` →
       `c.text` joined `"\n"`, or `"(image attached)"` when images
       were found but no text, else `JSON.stringify(content)`;
       other truthy non-string/non-array content →
       `JSON.stringify(content)`; falsy → `""`.
   - Assistant content string → `textContent`; array blocks:
     `type==="text"` → `textContent += block.text` (concat, no
     separator); `type==="tool_use"` → `{toolUseId: block.id,
     name: block.name, input: block.input || {}}`; other block
     types (incl. `thinking`) ignored. Text pushed to
     pendingAssistantContent only when truthy.
   - `msg` null/non-object throws (both sides) — `msg.role` deref.
5. After loop: final flush; scan history BACKWARD for last
   `userInputMessage` → splice out as `currentMessage` (trailing
   assistant turns stay in history). History cleanup: delete empty
   `userInputMessageContext`; falsy `modelId` → set to model.
   Merge consecutive `userInputMessage` entries: `content +=
   "\n\n" + current.content`; context merge — adopt `curCtx`
   wholesale when prev has none, else concat `toolResults` and
   `tools` arrays. No currentMessage → minimal
   `{userInputMessage:{content:"", modelId}}`.
6. `profileArn`: `authMethod ∈ {api_key, idc, external_idp}` →
   `providerSpecificData.profileArn || ""` (account-bound auth
   never uses the shared default ARN → avoids 403); else
   `profileArn || resolveDefaultProfileArn(authMethod)`.
   `payload.profileArn` set only when truthy.
7. `timestamp = new Date(entropy.now).toISOString()` —
   `entropy.now` missing/invalid → RangeError "Invalid time value"
   (both sides); `entropy` null → TypeError reading `.now`.
   `systemPromptParts`: `thinkingBudget !== null &&
   !usesNativeGptEffort` → `buildThinkingSystemPrefix(budget)`;
   `agentic` → `KIRO_AGENTIC_SYSTEM_PROMPT`; `extractClaudeSystemText
   (body.system)` truthy → appended. `extractClaudeSystemText`:
   falsy → `""`; string → itself; array → per element string→itself,
   else `s?.text || ""`, `.filter(Boolean).join("\n")`; other → `""`.
   `systemPrompt = parts.filter(Boolean).join("\n\n")`.
   `currentTimeContext = "[Context: Current time is " + timestamp
   + "]"`; `contentPrefix = [systemPrompt, currentTimeContext]
   .filter(Boolean).join("\n\n")`.
   NOTE: `systemPrompt` travels inside the first user turn via the
   session-replay `contentPrefix` mechanism — a top-level
   `systemPrompt` key is NEVER emitted (CodeWhisperer rejects it).
8. `sessionIdentity = resolveSessionIdentity({headers:
   credentials?.rawHeaders, body, connectionId:
   credentials?.connectionId, scope:"kiro"})` → `conversationId`.
   Session sources (in order): `metadata.user_id` claude-code
   session (`_session_<hex/dash>$` suffix or JSON
   `{"session_id":…}`) → `claude:<id>`; `x-claude-code-session-id`
   header → `claude:<id>`; antigravity body forms →
   `antigravity:<id>`; session headers `x-session-id`,
   `session-id`, `session_id`, `x-amp-thread-id`; body
   `prompt_cache_key`/`session_id`/`conversation_id` (string,
   JS-trimmed, ≤256 UTF-16 units). No source → random id
   (nondeterministic; recorded under pinned env).
9. `continuationId = resolveContinuationId({sessionId:
   conversationId, connectionId: credentials?.connectionId,
   scope:"kiro", ephemeral: sessionIdentity.ephemeral})` —
   computed but never read (kept for parity; output-inert).
10. `applyKiroSessionReplay({conversationId, connectionId,
    modelId: upstreamModel, systemPrompt, contentPrefix,
    currentContentPrefix: currentTimeContext, history,
    currentMessage})` → `{history, currentMessage}` (msg0
    freeze/replay store via `kirosessionreplay-rs`).
11. `canonicalizeKiroConversation({history, currentMessage,
    modelId: upstreamModel, toolSpecs, nameMap})` → `{history,
    currentMessage, valid, errors}`; on `!valid` → `console.error`
    `[Kiro] refusing invalid conversation (claude → kiro): <errors>
    | turns=<n>` and return `null`.
12. Payload `conversationState.currentMessage.userInputMessage`
    rebuilt as `{content: replayCurrent.content || "", modelId:
    upstreamModel, origin:"AI_EDITOR",
    userInputMessageContext (only when present), images (only when
    present)}`; `history: canonical.history`.
13. `inferenceConfig` created iff `maxTokens || temperature !==
    undefined || topP !== undefined`; keys `maxTokens`,
    `temperature` (`!== undefined` — null INCLUDED), `topP`
    (`!== undefined`).
14. `__kiroUpstreamModel` staged enumerable marker → adapter
    converts to non-enumerable `_kiroUpstreamModel` (value
    `upstreamModel`).
15. `_toolNameMap`: reverse of nameMap — `sanitized → original`
    for entries where `original !== sanitized`; real `Map` via
    `$map` marker on the wire; set only when `size > 0`.

## Verification

- `diff`: **253/253** recorded cases match (run with
  `RUST_ANYTHING_NOW_MS=1700000000000 RUST_ANYTHING_SEED=1` — the
  four no-session-source cases embed `generateBinaryStyleId`
  output; see Adapter notes).
- `parity-manual`: **115/115** vs staged `oracle.mjs`.
- `fuzz-parity`: **20000/20000** seeded fuzz vs oracle.
- `gate`: **all pass** (fmt, clippy, cargo test, unsafe, lockfile,
  ported, size 0.1x, error cases, panics, build, api, behavior).
- Consumer tests (`js/9router/tests`): all claude→kiro request-path
  suites pass — `translator/claude-kiro-direct` (22),
  `translator/kiro-tool-name-roundtrip` (6),
  `translator/bugs-kiro` (6), `translator/golden-request` (5),
  `translator/agent-client-fixes` (14),
  `translator/thinking-tool-result-turns` (6),
  `translator/thinking-unified` (73),
  `unit/kiro-conversation-canonicalization` (14),
  `unit/kiro-minimal-wire-payload` (2),
  `unit/kiro-model-slots` (7),
  `unit/kiro-tool-result-placeholder` (5),
  `unit/kiro-claude-opus-5-5` (11) — **171 tests green** (2
  expected-fail).

## Adapter notes

- `wireSafe` gates bigint/function/symbol, cycles, and non-plain
  objects to `.claude-to-kiro.orig.js` fallback.
- Result runs through shared `revive.mjs` semantics (crate-local
  `revive.mjs`): `$map`/`$set`/`$undefined`/`$num`/`$utf16`/
  `$bigint`/`$date`/`$bytes`/`$buffer` markers on the binary-wire
  path — `_toolNameMap` becomes a real `Map`.
- `__kiroUpstreamModel` → non-enumerable `_kiroUpstreamModel`
  conversion happens in the adapter (wire form must stay
  enumerable).
- Dep crates `session-manager`, `kiro-session-replay` and
  `translator-concerns` expose `napi-compat` cargo features gating
  their own `#[napi]` bridge exports; as path deps they build
  without it so no `rustAnythingWireInit` symbol collides.
- **Pinned env caveat (this machine, rust-anything 2.1.0)**: the
  installed CLI predates the `--pin-clock` driver feature, so
  `pinned.json` alone does not set `RUST_ANYTHING_*` env vars.
  `record`/`diff`/`gate` for this crate (and other pinned crates
  like `session-manager`) must be run with
  `RUST_ANYTHING_NOW_MS=1700000000000 RUST_ANYTHING_SEED=1`
  exported. Without `RUST_ANYTHING_CASE` the mulberry32 stream is
  continuous across cases rather than reseeded per case — still
  deterministic because record and diff replay the same cases in
  the same order in one process, and both sides link the same
  `sessionmanager-rs` pinned code.
