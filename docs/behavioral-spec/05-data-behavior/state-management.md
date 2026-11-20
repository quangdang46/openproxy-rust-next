# State Management — In-Memory Runtime State

Non-persisted (or partially persisted) runtime state: pending-request
counters, stats event emitter, recent-requests ring, connection-name cache,
observability write buffer, JWT secret / machine-id / CLI-secret files, and
process-lifetime caches. Reference: 9Router @ `1855aa4`.

All globals are stored on `globalThis` (`global._xxx`) so they survive
Next.js dev hot-reload module re-evaluation — same trick as
`driver.js`'s `_dbAdapter`.

---

### DB-STATE-01 — Global singletons registry

- **Description**: `usageRepo.js` initializes on `global`: `_pendingRequests
  {byModel, byAccount}`, `_lastErrorProvider {provider, ts}`,
  `_statsEmitter` (EventEmitter, maxListeners 50), `_pendingTimers {}`,
  `_recentRing {items, initialized}`, `_connectionMapCache {map, ts}`,
  `_statsEmitTimers {pending, update}`. `driver.js` uses
  `global._dbAdapter {instance, initPromise, logged}`.
- **Source**: `src/lib/db/repos/usageRepo.js` lines 19-38;
  `src/lib/db/driver.js` lines 4-6.
- **Trigger**: first import of usageRepo / first getAdapter.
- **Inputs**: none.
- **Processing**: `if (!global._x) global._x = ...` guards.
- **Outputs**: shared mutable state.
- **Side effects**: none beyond allocation.
- **Dependencies**: none.
- **Error cases**: none.
- **Edge cases**: hot-reload safe; multi-instance Next.js workers would
  each have own state (single-process assumption).
- **Test evidence**: `tests/unit/usage-*.test.js` rely on shared state.
- **OpenProxy comparison**: Rust equivalent = `AppState` + `Arc`-shared
  structs (`src/server/state.rs`); tokio broadcast/watch channels replace
  EventEmitter.
- **Rust migration requirements**: central `AppState` holding pending
  counters, emitter (tokio::sync::broadcast), ring buffer, caches — all
  `Arc`-shared and hot-reload-immune by construction.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-STATE-02 — Pending request tracking (`trackPendingRequest`)

- **Description**: In-memory counters of in-flight requests keyed by
  `modelKey = "{model} ({provider})"` (provider optional → bare model) in
  `byModel`, and per-`connectionId → modelKey` in `byAccount`. `started`
  increments, else decrements with `Math.max(0, …)` floor and key cleanup
  at zero. Each `started` arms a 60 s timeout (`PENDING_TIMEOUT_MS`) that
  force-zeros stale counters (crash/leak safety); `!started` clears the
  timer. `!started && error && provider` records
  `lastErrorProvider = {provider.toLowerCase(), ts: Date.now()}`.
  Schedules a debounced `"pending"` stats event (150 ms).
- **Source**: `src/lib/db/repos/usageRepo.js` — constants 14-17,
  `trackPendingRequest` 154-196, `scheduleStatsEvent` 40-48.
- **Trigger**: engine calls on request start/end (call sites in
  `src/sse`/`open-sse` — out of scope).
- **Inputs**: `(model, provider, connectionId, started, error=false)`.
- **Processing**: counter inc/dec + timer management + last-error stamp.
- **Outputs**: none (mutates globals); emits `"pending"` event debounced.
- **Side effects**: `statsEmitter` events drive `/api/usage/stream` SSE.
- **Dependencies**: statsEmitter, pendingTimers.
- **Error cases**: none (pure memory ops).
- **Edge cases**: double-decrement floors at 0; timer key
  `{connectionId}|{modelKey}`; error provider considered "recent" for
  10 s in readers (line 239).
- **Test evidence**: usage tests.
- **OpenProxy comparison**: OpenProxy likely tracks in-flight via
  `AppState`/semaphores — check `src/server/state.rs`,
  `usage_live.rs`.
- **Rust migration requirements**: identical counter semantics incl.
  60 s stale-reset and 10 s error-provider window; thread-safe maps.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact engine call sites (which events count as
  start/end, retry interplay) — belongs to core-engine spec.

### DB-STATE-03 — Stats emitter & SSE feed (`/api/usage/stream`)

- **Description**: `statsEmitter` (max 50 listeners) emits `"update"` and
  `"pending"`, debounced via `statsEmitTimers` (pending 150 ms default;
  update called with 250 ms from `saveRequestUsage`).
  `GET /api/usage/stream` opens an SSE stream: sends full `getUsageStats()`
  on connect and on each `"update"`; on `"pending"` sends a lightweight
  stats object refreshed via `getActiveRequests()` merged over cached
  stats; `: ping` comment every 25 s; cleanup on cancel/error.
- **Source**: `src/lib/db/repos/usageRepo.js` lines 22-25, 40-48, 311;
  `src/app/api/usage/stream/route.js` (read in full).
- **Trigger**: usage writes and pending changes; SSE clients.
- **Inputs**: event names.
- **Processing**: see description.
- **Outputs**: SSE `data: {json}\n\n` frames.
- **Side effects**: HTTP connections; emitter listener add/remove.
- **Dependencies**: usageRepo, `getUsageStats`, `getActiveRequests`.
- **Error cases**: send failure → mark closed, unsubscribe, clear
  keepalive.
- **Edge cases**: full stats only pushed after first `send()` completes
  (cachedStats gating for pending pushes).
- **Test evidence**: `tests/unit/usage-stream`-adjacent tests
  (`usage-route-lease.test.js`?).
- **OpenProxy comparison**: `src/server/usage_stream.rs`,
  `usage_live.rs` exist — verify SSE frame format parity.
- **Rust migration requirements**: broadcast channel + same debounce
  timings; identical SSE framing and ping interval.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-STATE-04 — Recent-requests ring & active requests

- **Description**: `_recentRing` caps at `RING_CAP = 50` entries; lazily
  initialized from last 50 `usageHistory` rows (id DESC → reversed).
  `pushToRing` appends on successful `saveRequestUsage` insert and trims.
  `getActiveRequests()` merges: pending `byAccount` counters →
  `{model, provider, account, count}` (account name via
  `getConnectionMapCached`, fallback `Account {id8}...`; modelKey parsed
  by regex `/^(.*) \((.*)\)$/`), plus deduped recent requests (skip
  zero-token entries; dedupe key `model|provider|prompt|completion|
  minute`; top 20), plus `errorProvider` if <10 s old.
- **Source**: `src/lib/db/repos/usageRepo.js` — constants 15-16,
  `pushToRing` 102-107, `ensureRingInitialized` 122-134,
  `getConnectionMapCached` 109-120 (30 s TTL), `getActiveRequests`
  198-241.
- **Trigger**: reads (`getActiveRequests`, `getUsageStats`) and writes.
- **Inputs**: usage entries, connection rows.
- **Processing**: see description.
- **Outputs**: `{activeRequests, recentRequests, errorProvider}`.
- **Side effects**: populates ring/cache.
- **Dependencies**: connectionsRepo, adapter.
- **Error cases**: all DB access try/catch → empty fallbacks.
- **Edge cases**: `modelKey` regex assumes `" (provider)"` suffix —
  models containing `" ("` could misparse (PARTIAL risk, low).
- **Test evidence**: usage tests.
- **OpenProxy comparison**: `src/server/usage_live.rs` — check parity.
- **Rust migration requirements**: same caps (50 ring, 30 s conn cache,
  20 recent, dedupe rule).
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-STATE-05 — `saveRequestUsage` write path (recap + side effects)

- **Description**: Full contract in DB-DATA-12; state-relevant extras:
  cost via `calculateCost` → `getPricingForModel` →
  `open-sse/providers/pricing.js#calculateCostFromTokens`; on successful
  insert → `pushToRing` + `scheduleStatsEvent("update", 250)`; entire
  function body try/catch → errors logged, never thrown (usage must not
  break requests).
- **Source**: `src/lib/db/repos/usageRepo.js` 136-152, 243-316.
- **Trigger**: engine after each upstream response.
- **Inputs**: entry `{timestamp?, provider, model, connectionId, apiKey,
  endpoint, tokens, status}`.
- **Processing**: dedupe → insert → daily rollup → lifetime counter, all
  in one `db.transaction`.
- **Outputs**: none.
- **Side effects**: DB writes; ring push; emitter event.
- **Dependencies**: pricingRepo, pricing constants.
- **Error cases**: swallowed + `console.error("Failed to save usage
  stats:", e)`.
- **Edge cases**: mutates `entry` in place (`entry.timestamp`,
  `entry.cost`).
- **Test evidence**: `*-usage-persistence.test.js`,
  `usage-api-key-attribution.test.js`.
- **OpenProxy comparison**: OpenProxy usage writer in `src/db` +
  `src/server` — verify dedupe rule ported.
- **Rust migration requirements**: never fail the request path on usage
  write errors; identical dedupe WHERE clause.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-STATE-06 — Observability write buffer (`requestDetailsRepo`)

- **Description**: `writeBuffer` array + `flushTimer` + `isFlushing` flag
  (module-level, NOT on global — resets on hot reload, losing buffered
  items; note). `saveRequestDetail` no-ops when disabled; pushes to
  buffer; immediate flush at `batchSize`; else arms `flushIntervalMs`
  timer. `flushToDatabase` loops until buffer empty, each iteration one
  transaction for all drained items + max-records prune. Config cached 5 s
  (`CONFIG_CACHE_TTL_MS`). Shutdown handlers (`beforeExit`, `SIGINT`,
  `SIGTERM`, `exit`) re-registered on module load (removes then adds —
  idempotent-ish but accumulates? `process.off` all four first, then `on`
  all four → exactly one registration per module instance).
- **Source**: `src/lib/db/repos/requestDetailsRepo.js` — config
  13-55, buffer 57-59, sanitize 61-69, flush 88-141, save 143-160,
  shutdown 207-224.
- **Trigger**: engine calls `saveRequestDetail` per request (when
  enabled).
- **Inputs**: detail objects.
- **Processing**: see DB-DATA-13.
- **Outputs**: DB rows.
- **Side effects**: timers, process signal handlers, console errors.
- **Dependencies**: settingsRepo (via dynamic import), adapter.
- **Error cases**: flush failure → log, `isFlushing` reset in finally;
  buffer retains items? NO — items already `splice`d out are lost on
  failure (drain-then-write: `writeBuffer.splice(0, len)` before the
  transaction; if transaction throws, those items are dropped — VERIFIED
  data-loss edge).
- **Edge cases**: `process.on("exit")` handler is sync — `await
  flushToDatabase()` inside won't complete on `exit` (async work doesn't
  run); `beforeExit` is the reliable one. Node `exit` event can't do async
  I/O — the registered async fn returns a promise that is ignored.
- **Test evidence**: requestDetails tests.
- **OpenProxy comparison**: OpenProxy `src/server/request_logger.rs` —
  verify batching/flush parity or document improvement.
- **Rust migration requirements**: bounded buffer + flush on interval/
  batch/shutdown; decide whether to fix the drain-then-write loss (likely
  INTENTIONAL_CHANGE to keep items on failure — flag for owner).
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether `exit`-handler flush actually works
  (async in exit handler — almost certainly does NOT flush; the sql.js
  adapter's debounced save may also lose last 100 ms — combined edge).

### DB-STATE-07 — Pricing cache

- **Description**: module-level `cache = {value, expiresAt}` TTL 5000 ms
  in `pricingRepo.js`; `invalidate()` on every mutation; NOT on global →
  resets on hot reload (harmless, just re-reads).
- **Source**: `src/lib/db/repos/pricingRepo.js` lines 6-12, 47, 76, 100,
  106.
- **Trigger**: `getPricing()` calls (usage cost calc, `/api/pricing` GET).
- **Inputs**: none.
- **Processing**: TTL check → rebuild merged pricing (user kv over
  `PROVIDER_PRICING` constants) → cache.
- **Outputs**: merged pricing object.
- **Side effects**: none.
- **Dependencies**: kv repo, `open-sse/providers/pricing.js`.
- **Error cases**: none (dynamic import failure propagates).
- **Edge cases**: stale up to 5 s after external DB write that bypassed
  repo (none known).
- **Test evidence**: `provider-pricing-*.test.js`.
- **OpenProxy comparison**: check OpenProxy pricing cache strategy.
- **Rust migration requirements**: TTL cache or direct read; 5 s parity
  optional (document if changed).
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-STATE-08 — Connection-name cache (`getConnectionMapCached`)

- **Description**: `_connectionMapCache {map, ts}` TTL 30 s; map
  `connectionId → name||email||id`; failures swallowed → stale/empty map
  returned.
- **Source**: `src/lib/db/repos/usageRepo.js` 16, 28, 109-120.
- **Trigger**: `getActiveRequests`, `getUsageStats`.
- **Inputs**: providerConnections rows.
- **Processing**: TTL-gated rebuild.
- **Outputs**: id→name map.
- **Side effects**: cache fill.
- **Dependencies**: connectionsRepo.
- **Error cases**: try/catch → returns whatever cache holds.
- **Edge cases**: renamed connections show old name up to 30 s.
- **Test evidence**: usage tests.
- **OpenProxy comparison**: N/A detail — fold into usage parity check.
- **Rust migration requirements**: same TTL or document change.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-STATE-09 — File-based secrets & identity (not in DB)

- **Description**: Three persisted secrets under `DATA_DIR`:
  - `jwt-secret`: 32-byte hex, generated on first load if
    `JWT_SECRET` env unset; mode 0600 (`dashboardSession.js` 12-24).
  - `machine-id`: raw machine id — `machineIdSync()` else random UUID;
    persisted mode 0600; cached in module var (`machineId.js` 16-32).
  - `auth/cli-secret`: 32-byte hex for CLI token derivation, mode 0600
    (`machineId.js` 35-47).
  - `getConsistentMachineId(salt)`: `sha256(rawId + salt +
    (salt==='9r-cli-auth' ? cliSecret : ''))` hex[0:16]; default salt
    `MACHINE_ID_SALT` env or `'endpoint-proxy-salt'`.
- **Source**: `src/lib/auth/dashboardSession.js` 9-24;
  `src/shared/utils/machineId.js` whole file.
- **Trigger**: auth/session/key generation/CLI token checks.
- **Inputs**: env vars, OS machine-id.
- **Processing**: file read-or-generate; HMAC/hash derivations.
- **Outputs**: secrets/derived ids.
- **Side effects**: file creation mode 0600.
- **Dependencies**: `DATA_DIR`, `node-machine-id`, `crypto`.
- **Error cases**: file write failure → in-memory value still used
  (catch {}); next boot regenerates → JWTs invalidate / CLI token changes.
- **Edge cases**: `JWT_SECRET` env overrides file entirely; CLI token =
  `getConsistentMachineId('9r-cli-auth')` cached in `dashboardGuard.js`
  module var (lines 10-14).
- **Test evidence**: auth tests under `tests/unit/auth`? (tests/auth dir
  exists).
- **OpenProxy comparison**: OpenProxy `src/db/crypto.rs` + auth —
  likely different secret storage (check `src/server/auth`, CLI `admin.key`
  mentioned in AGENTS.md secrets list).
- **Rust migration requirements**: decide file locations & formats for
  migration compat; document any divergence as INTENTIONAL_CHANGE.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether OpenProxy reads 9Router's
  `jwt-secret`/`machine-id` files for migration (probably not — flag).

### DB-STATE-10 — Runtime caches inventory (misc)

- **Description**: Additional module-level caches observed:
  `requestDetailsRepo` config cache (5 s); `pricingRepo` pricing cache
  (5 s); `usageRepo` conn map (30 s); `mitmAliasCache.js`,
  `consoleLogBuffer.js`, `modelCatalog` sync state,
  `grokBuildConfig.js`, `mimoLoginSession.js` exist under `src/lib` —
  not fully traced (out of depth; listed for completeness).
- **Source**: file names under `src/lib/`; cited caches above.
- **Trigger**: respective modules.
- **Inputs/Outputs**: per module.
- **Side effects**: stale reads within TTL.
- **Dependencies**: per module.
- **Error cases**: mostly swallow-and-default.
- **Edge cases**: caches are per-process; multi-instance deployments would
  diverge (single-instance product assumption).
- **Test evidence**: per-module tests.
- **OpenProxy comparison**: OpenProxy `src/db/watcher.rs` suggests a DB
  file watcher for cross-process cache invalidation — 9router has none
  (single process). INTENTIONAL_CHANGE candidate.
- **Rust migration requirements**: document which caches must be
  process-local vs shared; if OpenProxy watcher exists, decide parity.
- **Verification status**: PARTIAL (inventory only; mitmAliasCache,
  consoleLogBuffer, modelCatalog internals not read).
- **Unresolved questions**: contents/semantics of `mitmAliasCache.js`,
  `consoleLogBuffer.js`, `modelCatalog/sync.js` caches — follow-up if
  those modules migrate.
