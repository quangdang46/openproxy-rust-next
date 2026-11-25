# sessionManager — conversation-stable session ids (Antigravity/Codex)

Source: `js/9router/open-sse/utils/sessionManager.js` (9Router
`open-sse/utils/sessionManager.js`, 271 lines, imports `crypto` +
`MEMORY_CONFIG`).
Crate: `rust/session-manager` (N-API, `sessionmanager-rs`).

Consumers: `open-sse/executors/{antigravity,codex,grok-cli,opencode,opencode-go,
opencode-zen}.js`, `open-sse/handlers/chatCore.js`,
`open-sse/translator/{index.js,formats/claude.js,request/claude-to-kiro.js,
request/openai-to-gemini.js,request/openai-to-kiro.js}`,
`tests/unit/session-manager.test.js`.

## Ported (RUST_PASS) — all 8 exports

### Stores (module state → process-wide static)

Three insertion-ordered maps with FIFO caps, backed by `HashMap` +
`VecDeque`:

- `runtimeSessionStore` (cap 1000): `connectionId → {sessionId,lastUsed}`.
  `Map.set` on an existing key keeps position; miss at cap evicts oldest.
- `assistantSessionStore` (cap 5000): `sha16(scope:text) → {sessionId,…}`.
- `continuationStore` (cap 5000): `scope:conn:session → {continuationId,…}`.
  Hit path does `delete`+`set` — **moves key to newest position** (LRU).
- TTL: JS sweeps all three every `sessionCleanupIntervalMs` (30 min) for
  entries idle > `sessionTtlMs` (2 h). Ported as a **background thread**
  (`std::thread` + `Once`) with the same interval — closer than the lazy
  approximation used in `kiroSessionReplay` because these stores are read
  without expiry checks in JS.
- `clearSessionStore()` clears all three, returns `undefined`.

### `generateBinaryStyleId()`

`crypto.randomUUID() + Date.now().toString()` — RFC-4122 v4 UUID (version/variant
bits set) + epoch-millis decimal. Nondeterministic.

### `deriveSessionId(connectionId)`

`!connectionId` → fresh id, **not stored**. Else store hit → touch
`lastUsed`, return stored id; miss → cap-evict, store, return new id.
Map keys are the raw JS values: port uses type-tagged keys
(`s\0…`, `n\0…`, `b\0…`, `-0`→`0`); **object/array keys cannot cross the
bridge** — they always miss and are not stored (unreachable in practice:
each bridged call deserializes fresh objects, and JS identity-keyed hits
require the same reference).

### `resolveSessionIdentity({headers, body, connectionId, workspaceId, scope=""} = {})`

Exact V8 destructure errors (`'headers'` first prop, `(intermediate value)`
×3 form for `null`). Priority:

1. **Client session** → `{sessionId, ephemeral:false}`:
   - `claude:` — `extractClaudeCodeSession(body.metadata.user_id)`: string
     ending `_session_([a-f0-9-]+)$` (case-sensitive) → capture; else if
     starts with `{`, `JSON.parse` → `.session_id` → normalize; OR
     `headers["x-claude-code-session-id"]`.
   - `antigravity:` — `body.request.sessionId` (`!= null && !== ""` →
     `String(sid)` → normalize, **returns null immediately** on normalize
     failure without trying requestId) OR `body.requestId` matching
     `/^[a-z]+\/([0-9a-f-]{36})\//i` (ASCII letters, exactly 36 hex/dash).
   - Bare session headers in order `x-session-id`, `session-id`,
     `session_id`, `x-amp-thread-id` → first normalized hit.
   - `x-client-request-id` header (skipped when `scope === "kiro"`).
   - Body fallbacks: `prompt_cache_key` → `session_id` → `conversation_id`
     → `metadata.user_id` raw (last skipped for kiro).
   - `headerValue`: `headers[key] ?? headers[key.toLowerCase()]` then
     `normalizeSessionId` — **no case-insensitive lookup**, non-string
     values rejected.
   - `normalizeSessionId`: string-only, JS-trim, non-empty, ≤256 UTF-16
     units.
2. **Assistant-text hash** (skipped for kiro): accumulate `role==="assistant"`
   text from `body.messages`/`body.input` (string content, or array parts
   `c.text || c.output || ""` with JS `||`/ToString), UTF-16 length ≥50,
   `sha16(`${scope}:${text.slice(0,50)}`)` → store or generate.
3. **workspaceId** normalized → `{…, ephemeral:false}`.
4. kiro → `{sessionId: generateBinaryStyleId(), ephemeral:true}`.
5. else `deriveSessionId(connectionId)` → `{…, ephemeral:false}`.

`${scope}`/`${connectionId || ""}` template coercion uses full JS
`ToString` (null→`"null"`, arrays→`,`-join, objects→`"[object Object]"`).

### `resolveSessionId(opts = {})`

`resolveSessionIdentity(opts).sessionId`; `null` opts flows into the inner
destructure and throws `'headers'` TypeError (verified vs V8).

### `resolveContinuationId({sessionId, connectionId, scope="", ephemeral=false} = {})`

`ephemeral` truthy → plain `crypto.randomUUID()` (no timestamp, not
stored). Else key `` `${scope}:${connectionId||""}:${sessionId||""}` `` →
store hit refreshes position + `lastUsed`; miss → cap-evict, store new uuid.

### `captureSessionId(body, credentials, connectionId, scope = "")`

`resolveSessionId({headers: credentials?.rawHeaders, body, connectionId,
scope})`.

### `toNumericSessionId(sessionId)` — fully deterministic

`normalizeSessionId` → null for non-strings/empty/>256. `/^-?\d+$/`
(ASCII digits) → passthrough. Else `sha256(v)`, first 8 bytes big-endian
`& 0x7fffffffffffffff` → `"-<decimal>"`.

## Verification

- `record --count 0 --inputs inputs.jsonl` (nondeterministic exports can't
  be diffed): **49/49 cases match** (2 throws — the `null` destructure
  TypeErrors), covering every extraction priority, trim/normalize edges,
  kiro scope skips, workspaceId, `toNumericSessionId` hash/passthrough,
  `clearSessionStore`.
- Nondeterministic paths verified by smoke: UUID v4 shape, `deriveSessionId`
  stable per connection, continuation LRU-stable, assistant-hash stable,
  `clearSessionStore` resets, kiro `ephemeral:true`.
- Repo tests `session-manager.test.js` + `kiro-conversation-canonicalization.test.js`:
  **36/36 through the bridge**.
- `cargo fmt` / `clippy -D warnings` / `cargo test`: clean.
- `rust-anything gate`: all pass except known env-wide `build` manifest bug
  and the expected stale-recording note (JS is the adapter; re-recorded
  against the restored original).

## INTENTIONAL_CHANGE / limitations

- `deriveSessionId`/`generateBinaryStyleId` wire+JSON paths only accept
  strings (napi `String`); non-string `connectionId` throws a bridge type
  error where JS would generate/store under the raw value. Internal
  `resolveSessionIdentity` handles arbitrary values correctly.
- `captureSessionId`'s positional `scope` is a raw (non-JSON) bridge arg:
  explicit `null` collapses to the `""` default (JS would keep `null`,
  affecting only the assistant-hash scope string — output is a random id
  either way).
- Object/array `Map` keys (e.g. object `connectionId`) always miss — JS
  identity-keyed hits require the same reference, unreachable across the
  bridge.
