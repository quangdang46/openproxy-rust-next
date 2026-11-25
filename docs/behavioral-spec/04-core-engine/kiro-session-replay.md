# kiroSessionReplay — Kiro `msg0` session-start freeze/replay

Source: `js/9router/open-sse/utils/kiroSessionReplay.js` (9Router
`open-sse/utils/kiroSessionReplay.js`, 144 lines, imports `MEMORY_CONFIG`).
Crate: `rust/kiro-session-replay` (N-API, `kirosessionreplay-rs`).

Consumers: `open-sse/translator/request/{claude-to-kiro,openai-to-kiro}.js`,
`tests/unit/kiro-conversation-canonicalization.test.js`.

Purpose (source docstring): preserve Kiro cacheability by freezing the first
user message (`msg0`) for a session, replaying that exact message as the first
history user on later turns, and injecting volatile current-time context only
into the current turn.

## Ported (RUST_PASS) — whole module, both exports

### Module state

- `sessionStartStore`: `Map<key, {sessionStart, modelId, systemPrompt,
  lastUsed}>` with `MAX_SESSION_STARTS = 5000` FIFO eviction (oldest inserted
  key dropped when full; re-`set` of an existing key keeps its position).
- Key: `` `${connectionId || ""}:${conversationId || ""}` `` — JS `||`
  semantics (falsy → `""`, truthy non-strings stringified).
- TTL: JS runs `setInterval` cleanup every `MEMORY_CONFIG.
sessionCleanupIntervalMs` (30 min) deleting entries idle >
`sessionTtlMs` (2 h). Rust approximates with **lazy TTL-on-access** (expiry
checked in `store_get`/`store_touch`); the interval itself is not ported —
entries can linger in memory past TTL until next access, which is
observably identical for all outputs.
- `clearKiroSessionReplayStore()` clears the store.

### `applyKiroSessionReplay({...} = {})`

Destructured single arg with defaults `systemPrompt=""`,
`contentPrefix=""`, `currentContentPrefix=""`, `history=[]`. Exact V8
semantics:

- `f(null)` → `TypeError: Cannot destructure property 'conversationId' of
  '(intermediate value)(intermediate value)(intermediate value)' as it is
  null.` (the `= {}` default makes V8 print the intermediate-value form).
  `f()`/`f(undefined)` → defaults apply. Non-object primitives → empty
  destructure.
- `clone(v)` = `JSON.parse(JSON.stringify(v))` — ported as `json_roundtrip`:
  drops `undefined` object values, `$bytes`→index-props object,
  `$buffer`→`{"type":"Buffer","data":[…]}`, Map/Set→`{}`, non-finite→`null`.
- `baseHistory = clone(history) || []`, `baseCurrent = clone(currentMessage)
  || {userInputMessage:{content:""}}` — `||` falsy fallback (null,
  undefined, `0`, `""`, `false`, `NaN` all fall back).
- Replay hit requires `conversationId` truthy AND stored
  `modelId === modelId` AND `systemPrompt === systemPrompt` (JS strict eq
  incl. object identity — non-primitive modelId never matches a stored
  clone, since the store keeps the original reference while incoming args
  are fresh JSON clones; ported via `js_strict_eq`).
- Replay path: stored `sessionStart` is cloned + `modelId` ensured, then
  either replaces `baseHistory[firstUserIndex]` (when first user entry is at
  index 0 with no `toolResults`) or is `unshift`ed (with a synthetic
  `{assistantResponseMessage:{content:"..."}}` appended when history becomes
  length 1). `currentMessage` gets `currentContentPrefix` only.
- First-turn paths: (a) first user at index 0 w/o toolResults → that entry
  becomes `sessionStart` (prefixed with `contentPrefix`) and `currentMessage`
  gets `currentContentPrefix`; (b) a later user entry exists → synthetic
  `{userInputMessage:{content:"",modelId}}` sessionStart is unshifted;
  (c) no user entry → `sessionStart = prefixUserMessage(baseCurrent,
  contentPrefix)` and `nextCurrent = clone(sessionStart)` (both get
  `contentPrefix`, NOT `currentContentPrefix`).
- `ensureUserMessageModelId`: sets `userInputMessage.modelId` only when the
  message has `userInputMessage`, it lacks truthy `modelId`, and `modelId`
  is truthy.
- `prefixUserMessage`: `contentPrefix` truthy → prepends
  `` `${prefix}\n\n${content}` `` (or bare prefix when content falsy).
  Throws `TypeError: Cannot create property 'userInputMessage' on <desc>`
  when the cloned message is a primitive (strict-mode assignment).
- `history` non-array → `findIndex` TypeError surfaces from
  `find_first_user_index` (`history.findIndex is not a function` family).
- Returns fresh `{history, currentMessage, replayed}`; inputs are never
  mutated (everything goes through `clone`).

## Verification

- `rust-anything record` + hand-written `inputs.jsonl`: **26/26 cases match**
  (2 throws), covering replay hit/miss, `systemPrompt` change, prefix
  injection, toolResults blocking replace, no-user history, non-array
  history, `currentMessage:null`, missing `conversationId`, primitive arg,
  non-string `modelId`/`systemPrompt`, and `clearKiroSessionReplayStore`
  mid-sequence.
- Repo test `tests/unit/kiro-conversation-canonicalization.test.js`: 14/14.
- `cargo fmt` / `clippy -D warnings` / `cargo test`: clean.
- `rust-anything gate`: all pass except the known env-wide
  `rust-anything build` manifest-path bug (workaround: `cargo build
  --release` + copy DLL→`.node`).

## INTENTIONAL_CHANGE notes

- TTL enforced lazily on access rather than on a 30-min interval — no
  observable output difference.
- `setInterval` handle/`unref` not ported (no timers in the crate).
