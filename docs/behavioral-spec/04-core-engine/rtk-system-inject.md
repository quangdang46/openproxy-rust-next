# RTK system-prompt injector (`open-sse/rtk/systemInject.js`)

Status: **RUST_PASS** — `rust/rtk-system-inject` crate, N-API via `index.cjs`.

Source of truth: `js/9router/open-sse/rtk/systemInject.js` (293 lines) @
9Router baseline. Single export: `injectSystemPrompt(body, format, prompt)`.

## Contract

Appends an instruction prompt into the system-message slot of the final
request `body`, dispatching by `format` label and wire shape so it works for
translated and native-passthrough flows. Called by `caveman.js`
(`injectCaveman`), `ponytail.js` (`injectPonytail`), and `customPrompt.js`
(`injectCustomPrompt`) from `handlers/chatCore.js` post-translate savers.

**Fail-open everywhere**: every body access/mutation sits inside try/catch;
any error leaves `body` untouched. Return value is always `undefined`;
effect is in-place mutation of `body`.

## Dispatch order (exact)

1. `!body || !prompt` → return; `typeof body !== "object"` → return.
2. `isKiroBody(body)` (conversationState history/currentMessage turn shape)
   or `format === "kiro"` → `injectKiroSystem`.
3. `format === "claude"` → `injectClaudeSystem` (decided by label BEFORE
   shape sniff — Anthropic rejects `role:"system"` inside `messages[]`).
4. `format ∈ {gemini, gemini-cli, vertex, antigravity}` →
   `injectGeminiSystem` (antigravity wraps Gemini shape in `body.request`).
5. Shape sniff for OpenAI-shaped formats:
   - `typeof body.instructions === "string"` → `injectInstructionsSystem`
   - `Array.isArray(body.messages)` → `injectChatSystem`
   - `Array.isArray(body.input)` → `injectResponsesInputSystem`
   - `typeof body.input === "string"` → untouched
   - otherwise → no-op

## Per-format semantics

- **instructions**: `hasPrompt` idempotency → `curr ? curr+SEP+prompt : prompt`.
- **chat `messages[]`**: scan system/developer messages for prompt (string
  content via `hasPrompt`; array content via `part.text` `hasPrompt`); else
  append to first system/developer message — string content dedup-appends,
  array content pushes `{type:"text",text:prompt}` unless a block's
  `text === prompt` strictly, other content → `msg.content = prompt` raw;
  no system message → `unshift({role:"system",content:prompt})`.
- **responses `input[]`**: same but `type === "message"` items and
  `input_text` blocks; unshift wraps content in
  `[{type:"input_text",text:prompt}]`.
- **claude `system`**: string → dedup-append (`sys.length > 0`); array →
  strict `b.text === prompt` dedup then insert `{type:"text",text:prompt}`
  before the LAST block with truthy `cache_control` (scanned from the end),
  else push; anything else (absent/null/number/object) → `system = prompt`.
- **gemini**: target = `body.request` iff truthy object/array, else body;
  key = `system_instruction` iff `hasOwnProperty` (own key incl.
  undefined-valued) else `systemInstruction`; existing `sys.parts` array →
  strict `p.text === prompt` dedup then `parts.push({text:prompt})`;
  otherwise `target[key] = {parts:[{text:prompt}]}`.
- **kiro**: first `history[]` item with truthy `userInputMessage`, else
  `currentMessage.userInputMessage`; `content` non-string → `""`;
  dedup-append; **never writes top-level `systemPrompt`** (kiro.dev 400s
  `REQUEST_BODY_INVALID` on that field — v0.5.59 regression note in source).

## Idempotency primitives

- `hasPrompt(haystack, prompt)`: `!haystack` or non-string → false;
  `haystack === prompt` or `haystack.split("\n\n").includes(prompt)` —
  exact SEP-delimited segment match, NOT substring.
- `dedupStringAppend(curr, prompt)`: falsy curr → prompt; hasPrompt → curr;
  else `` `${curr}\n\n${prompt}` ``.

## JS semantics replicated in Rust

- JS truthiness/falsiness (`0`, `""`, `null`, `undefined`, `NaN` falsy).
- Strict `===` equality incl. cross-type (number 5 ≠ string "5").
- `hasOwnProperty` own-key check including `undefined`-valued keys.
- In-place mutation ordering: single edit per call (`set` property or
  `insert`/`splice` into array); key insertion order preserved via
  order-preserving map rebuild (`js_set_prop` pattern).
- `typeof x === "object"` includes arrays (e.g. `body.request = []` is a
  valid gemini target).
- Optional-chaining `cs?.history`/`cs?.currentMessage?.userInputMessage`
  on non-object intermediates → undefined, not throw.

## Bridge design

`injectSystemPrompt` returns `undefined` and mutates — the port exports
`injectSystemPromptEdits(body, format, prompt) → { edits }` where each edit
is `{"op":"set","path":[...],"value":v}` or
`{"op":"insert","path":[...array...],"index":n,"value":v}`. The JS adapter
(`open-sse/rtk/systemInject.js`) replays edits per-edit inside try/catch,
mirroring the original's per-site fail-open catches (frozen arrays/objects
verified identical). `index.cjs` additionally exposes
`injectSystemPrompt` (returns `undefined`) solely so `rust-anything diff`
can invoke the 48 recorded cases.

Stays JS: the prompt constants (`cavemanPrompts.js`, `ponytailPrompt.js`,
custom-prompt registry) and all RTK orchestration (`rtk/index.js`,
`autodetect.js`, `headroom.js`, `applyFilter.js`, `pxpipe.js`).

## Verification

- Recorded diff: **48/48** cases (`ok: {$undefined:true}`; stale-fingerprint
  warning expected — JS source is now the adapter).
- Manual mutation parity (`parity-manual.mjs`): **10152/10152** body ×
  format × prompt × freeze-state combos, canonical-JSON compared including
  frozen-object fail-open paths.
- Consumer tests: `system-inject`, `caveman-prompts`, `custom-prompt`,
  `rtk-cursor-pretranslate` — **66/66 pass**.
- `cargo fmt`, `clippy --all-targets` clean, `cargo test` ok.
