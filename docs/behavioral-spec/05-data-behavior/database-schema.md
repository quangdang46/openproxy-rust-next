# Database Schema & Layout

SQLite schema (`SCHEMA_VERSION = 2`), PRAGMAs, file locations, and the
declarative `TABLES` registry that drives both fresh installs and additive
sync. Reference: 9Router @ `1855aa4`, `src/lib/db/schema.js`,
`src/lib/db/paths.js`, `src/lib/dataDir.js`.

---

### DB-DATA-01 — Data directory resolution

- **Description**: `DATA_DIR` is resolved once at module load. Order:
  `process.env.DATA_DIR` → platform default. On Windows, a `DATA_DIR` value
  starting with `/` (Unix absolute path, e.g. from a Linux `.env`) is rejected
  with a console warning and falls back to the default. If `mkdirSync` of the
  configured dir fails with `EACCES`/`EPERM`, falls back to default; other
  errors rethrow. Defaults: Windows → `%APPDATA%/9router` (fallback
  `~/AppData/Roaming/9router`), other platforms → `~/.9router`.
- **Source**: `src/lib/dataDir.js`, `defaultDir` lines 7-12, `getDataDir`
  lines 14-35, `DATA_DIR` export line 37.
- **Trigger**: first import of `dataDir.js` (module side effect).
- **Inputs**: env `DATA_DIR`; `process.platform`; `APPDATA` env.
- **Processing**: validation + `fs.mkdirSync(configured, {recursive:true})`.
- **Outputs**: absolute path string exported as `DATA_DIR`.
- **Side effects**: creates the directory on disk; console warnings.
- **Dependencies**: `node:fs`, `node:path`, `node:os`.
- **Error cases**: `EACCES`/`EPERM` → silent fallback to default dir;
  other mkdir errors → throw.
- **Edge cases**: Windows + Unix-style `DATA_DIR` → warn + fallback;
  missing `APPDATA` → `~/AppData/Roaming`.
- **Test evidence**: none found directly; covered indirectly by db tests
  (`tests/unit/db-*.test.js` set `DATA_DIR` to tmp).
- **OpenProxy comparison**: `reference/openproxy/src/db/mod.rs` uses
  `data_dir`/`~/.openproxy` conventions — verify the env-var contract matches
  what OpenProxy exposes (likely `OPENPROXY_DATA_DIR` or CLI flag — check
  `src/cli/config.rs`).
- **Rust migration requirements**: single resolved data dir at startup;
  same fallback semantics; DB path must be overridable for tests.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether OpenProxy intentionally uses a different
  dir name (`openproxy` vs `9router`) — likely intentional; confirm with owner.

### DB-DATA-02 — DB file & directory layout

- **Description**: All SQLite state lives in `DATA_DIR/db/data.sqlite`
  (`DB_DIR = DATA_DIR/db`, `DATA_FILE = DB_DIR/data.sqlite`,
  `BACKUPS_DIR = DB_DIR/backups`). `ensureDirs()` creates `DATA_DIR`,
  `DB_DIR`, `BACKUPS_DIR` recursively. Legacy JSON files (pre-SQLite)
  expected at `DATA_DIR/db.json`, `usage.json`, `disabledModels.json`,
  `request-details.json` (`LEGACY_FILES`).
- **Source**: `src/lib/db/paths.js` lines 5-18.
- **Trigger**: `ensureDirs()` called by `initAdapter()` (driver.js line 85)
  and `makeBackupDir` (backup.js line 20).
- **Inputs**: none (derived from `DATA_DIR`).
- **Processing**: `fs.mkdirSync(..., {recursive:true})` for each missing dir.
- **Outputs**: directories on disk.
- **Side effects**: filesystem mutation.
- **Dependencies**: `src/lib/dataDir.js`.
- **Error cases**: mkdir failure propagates (driver init fails → all DB
  calls fail).
- **Edge cases**: none beyond DATA_DIR rules.
- **Test evidence**: `tests/unit/db-driver-chain.test.js`,
  `db-migration-chain.test.js`.
- **OpenProxy comparison**: OpenProxy stores SQLite under its own data dir
  (`src/db/mod.rs` `data_dir`); check whether it keeps a `db/` subdir and
  `backups/` layout — `src/db/backups.rs` exists.
- **Rust migration requirements**: identical relative layout if file-level
  compatibility with 9Router data dirs is required; otherwise document as
  intentional change.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether migration must read an existing 9Router
  `~/.9router` dir or only import via `importDb` payload.

### DB-DATA-03 — SQLite PRAGMA set

- **Description**: Every adapter executes `PRAGMA_SQL` on open:
  `journal_mode=WAL`, `synchronous=NORMAL`, `temp_store=MEMORY`,
  `mmap_size=30000000`, `cache_size=-64000` (64 MB), `foreign_keys=ON`,
  `busy_timeout=5000`.
- **Source**: `src/lib/db/schema.js`, `PRAGMA_SQL` lines 8-16.
- **Trigger**: adapter creation (`create*Adapter` in each adapter file).
- **Inputs**: none.
- **Processing**: `db.exec(PRAGMA_SQL)` (see `sqljsAdapter.js` line ~17).
- **Outputs**: connection-level pragmas.
- **Side effects**: enables WAL mode → creates `data.sqlite-wal`/`-shm`
  files; busy timeout 5 s for concurrent writers.
- **Dependencies**: none.
- **Error cases**: pragma failure depends on driver (sql.js is in-memory
  then persisted).
- **Edge cases**: `foreign_keys=ON` but schema declares no FOREIGN KEY
  constraints — effectively a no-op today.
- **Test evidence**: `tests/unit/db-concurrent.test.js`, `db-benchmark.test.js`.
- **OpenProxy comparison**: OpenProxy claims "SQLite WAL" in AGENTS.md;
  verify pragma parity in `src/db/sqlite/mod.rs`.
- **Rust migration requirements**: rusqlite `bundled` feature; set the same
  pragmas; keep WAL for concurrent readers/writers.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-DATA-04 — Table: `_meta`

- **Columns**: `key TEXT PRIMARY KEY`, `value TEXT NOT NULL`.
- **Purpose**: key/value metadata. Known keys: `schemaVersion`,
  `backupSchemaVersion`, `appVersion`, `migratedAt`,
  `totalRequestsLifetime` (written by `usageRepo.saveRequestUsage` and
  `migrate.js` legacy import).
- **Source**: `src/lib/db/schema.js` lines 22-27;
  writers: `src/lib/db/helpers/metaStore.js` lines 9-22,
  `src/lib/db/repos/usageRepo.js` lines 303-305,
  `src/lib/db/migrate.js` lines 274-276.
- **Trigger**: migration bookkeeping and lifetime usage counter.
- **Inputs**: string key/value pairs.
- **Processing**: `INSERT ... ON CONFLICT(key) DO UPDATE`.
- **Outputs**: rows.
- **Side effects**: none beyond the row.
- **Dependencies**: `metaStore` helpers.
- **Error cases**: value stored via `String(value)` — non-string values are
  stringified silently.
- **Edge cases**: `totalRequestsLifetime` incremented inside the same
  transaction as usage insert (usageRepo.js 303-305).
- **Test evidence**: `tests/unit/db-migration-chain.test.js`.
- **OpenProxy comparison**: OpenProxy `_meta` table identical
  (`src/db/sqlite/schema.rs` lines 20-24); check `migrations.rs` usage.
- **Rust migration requirements**: same key/value semantics; all writes
  upsert.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-DATA-05 — Table: `settings`

- **Columns**: `id INTEGER PRIMARY KEY CHECK (id = 1)`, `data TEXT NOT NULL`
  (single-row JSON blob).
- **Purpose**: all dashboard/server settings (see `settings.md` /
  `settingsRepo.js` `DEFAULT_SETTINGS` lines 7-70 for the full key list).
- **Source**: `src/lib/db/schema.js` lines 28-33;
  read/write: `src/lib/db/repos/settingsRepo.js` `readRaw` 72-76,
  `updateSettings` 113-126.
- **Trigger**: `getSettings()` / `updateSettings()` calls.
- **Inputs**: JSON object merged over current row.
- **Processing**: read-merge-write inside `db.transaction` (atomic against
  concurrent updates, settingsRepo.js 112-124).
- **Outputs**: merged settings object (with defaults applied on read).
- **Side effects**: row upsert; callers apply side effects (proxy env,
  combo rotation reset, auto-ping config).
- **Dependencies**: `getAdapter`, `parseJson`/`stringifyJson`.
- **Error cases**: corrupt JSON → `parseJson` returns `{}` (data loss
  tolerated silently).
- **Edge cases**: `CHECK (id = 1)` guarantees single row; absent row →
  defaults only.
- **Test evidence**: settings tests under `tests/unit` (e.g.
  `key-access-migration.test.js` touches settings-adjacent flows).
- **OpenProxy comparison**: identical table
  (`src/db/sqlite/schema.rs` lines 27-31).
- **Rust migration requirements**: single-row JSON blob; defaults merge at
  read time; atomic read-modify-write.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-DATA-06 — Table: `providerConnections`

- **Columns**: `id TEXT PRIMARY KEY`, `provider TEXT NOT NULL`,
  `authType TEXT NOT NULL`, `name TEXT`, `email TEXT`, `priority INTEGER`,
  `isActive INTEGER DEFAULT 1`, `data TEXT NOT NULL` (JSON of all remaining
  fields — tokens, providerSpecificData, health state), `createdAt TEXT NOT
  NULL`, `updatedAt TEXT NOT NULL`.
- **Indexes**: `idx_pc_provider(provider)`,
  `idx_pc_provider_active(provider, isActive)`,
  `idx_pc_priority(provider, priority)`.
- **Purpose**: one row per provider account/credential (OAuth, apikey,
  cookie, access_token). Credentials live inside the `data` JSON.
- **Source**: `src/lib/db/schema.js` lines 34-52;
  row mapping: `src/lib/db/repos/connectionsRepo.js` `rowToConn` 35-50,
  `connToRow` 52-66, `upsert` 68-79.
- **Trigger**: provider/account CRUD, OAuth login flows, token refresh
  updates, health/status updates.
- **Inputs**: connection objects; `OPTIONAL_FIELDS` whitelist (lines 5-11)
  plus `providerSpecificData`, `email`.
- **Processing**: upsert by `id`; `isActive` stored as 0/1; everything not a
  column goes into `data` JSON.
- **Outputs**: merged connection objects; list sorted by
  `priority || 999` ascending (getProviderConnections lines 92-103).
- **Side effects**: priority renormalization on delete/reorder
  (`reorderInTx` 120-133); health-state reset when `testStatus === "active"`
  is written (`resetHealthStateOnActivation` 15-33).
- **Dependencies**: `uuid`, adapter.
- **Error cases**: name collision on apikey connection with
  `allowOverwrite === false` → typed error `PROVIDER_NAME_CONFLICT`
  (lines 202-211).
- **Edge cases**: Codex OAuth dedup requires matching
  `providerSpecificData.chatgptAccountId` (lines 164-172); workspace
  providers compare workspace id presence (175-178); username matching for
  non-workspace OAuth (179-189); `access_token` authType never dedups.
- **Test evidence**: `tests/unit/db-concurrent.test.js`,
  `key-access-migration.test.js`, provider tests under `tests/unit`.
- **OpenProxy comparison**: same table
  (`src/db/sqlite/schema.rs` lines 37-61); OpenProxy adds encrypted `data`
  column via `src/db/crypto.rs` — INTENTIONAL_CHANGE (encrypted secrets).
  OpenProxy also has `monthly_budget_usd` on apiKeys (schema.rs 107).
- **Rust migration requirements**: preserve dedup rules verbatim (they
  encode real multi-account bugs); transactions around create/update/delete;
  priority = MAX(priority)+1 on insert without full reorder.
- **Verification status**: VERIFIED.
- **Unresolved questions**: full set of writers of `modelLock_*` fields and
  `backoffLevel` (health state) — see `04-core-engine` specs / provider
  health module; mark PARTIAL for health-state semantics.

### DB-DATA-07 — Table: `providerNodes`

- **Columns**: `id TEXT PRIMARY KEY`, `type TEXT`, `name TEXT`,
  `data TEXT NOT NULL`, `createdAt`, `updatedAt`.
- **Index**: `idx_pn_type(type)`.
- **Purpose**: user-defined compatible provider endpoints
  (`openai-compatible`, `anthropic-compatible`, `custom-embedding`). Node id
  doubles as the `provider` key on connections.
- **Source**: `src/lib/db/schema.js` lines 53-63;
  `src/lib/db/repos/nodesRepo.js` (whole file).
- **Trigger**: dashboard provider-node CRUD.
- **Inputs**: `{type, name, prefix, apiType, baseUrl}`.
- **Processing**: `nodeToRow`/`rowToNode` JSON blob pattern; delete also
  removes `kv` rows `customModels` with key prefix `{id}|%` (lines 85-96).
- **Outputs**: node objects.
- **Side effects**: deleting a node cascades to its custom models; the API
  layer additionally deletes connections (`/api/provider-nodes/[id]`).
- **Dependencies**: adapter, uuid.
- **Error cases**: none at repo level (returns null/removed object).
- **Edge cases**: `createProviderNode` accepts caller-supplied `id`.
- **Test evidence**: provider-node tests in `tests/unit`.
- **OpenProxy comparison**: same table (`schema.rs` 65-77).
- **Rust migration requirements**: same cascade semantics.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DB-DATA-08 — Table: `proxyPools`

- **Columns**: `id TEXT PRIMARY KEY`, `isActive INTEGER DEFAULT 1`,
  `testStatus TEXT`, `data TEXT NOT NULL`, `createdAt`, `updatedAt`.
- **Indexes**: `idx_pp_active(isActive)`, `idx_pp_status(testStatus)`.
- **Purpose**: named proxy endpoints (`http`, `vercel`, `cloudflare`,
  `deno`, `netlify`) bindable to connections via
  `providerSpecificData.proxyPoolId`.
- **Source**: `src/lib/db/schema.js` lines 64-77;
  `src/lib/db/repos/proxyPoolsRepo.js`.
- **Trigger**: `/api/proxy-pools*` CRUD; usage counting scans connections.
- **Inputs**: `{name, proxyUrl, noProxy, type, isActive, strictProxy,
  testStatus, lastTestedAt, lastError}`.
- **Processing**: JSON-blob `data` column; list sorted by `updatedAt` desc
  (lines 42-52).
- **Outputs**: pool objects.
- **Side effects**: API layer blocks delete while any connection references
  the pool (`proxy-pools/[id]/route.js` DELETE → 409 with
  `boundConnectionCount`).
- **Dependencies**: adapter, uuid.
- **Error cases**: none at repo level.
- **Edge cases**: `isActive` default true; `testStatus` default `"unknown"`.
- **Test evidence**: proxy-pool tests under `tests/unit`.
- **OpenProxy comparison**: same table (`schema.rs` 80-96).
- **Rust migration requirements**: preserve 409-on-bound-delete contract.
- **Verification status**: VERIFIED.
- **Unresolved questions**: who writes `testStatus`/`lastError` (the
  `/api/proxy-pools/[id]/test` endpoint — out of deep-read scope).

### DB-DATA-09 — Table: `apiKeys`

- **Columns**: `id TEXT PRIMARY KEY`, `key TEXT UNIQUE NOT NULL`, `name
  TEXT`, `machineId TEXT`, `isActive INTEGER DEFAULT 1`, `createdAt TEXT
  NOT NULL`, `accessRestricted INTEGER DEFAULT 0`, `accessAllow TEXT`.
- **Index**: `idx_ak_key(key)`.
- **Purpose**: dashboard-issued client API keys (`sk-{machineId}-{keyId}-
  {crc8}`). `access*` columns encode per-key model/endpoint allow lists
  (fail-closed semantics).
- **Source**: `src/lib/db/schema.js` lines 78-92;
  `src/lib/db/repos/apiKeysRepo.js`;
  access encoding: `src/shared/utils/keyAccess.js`
  (`keyAccessFromColumns`/`keyAccessToColumns`/`validateKeyAccessInput`),
  constants `src/shared/constants/keyAccess.js`.
- **Trigger**: `/api/keys*` CRUD; `/v1` auth via `getApiKeyByKey` +
  `validateApiKey`.
- **Inputs**: `{name, machineId}` for create; `{isActive, access}` for
  update.
- **Processing**: key generated by `generateApiKeyWithMachine` (HMAC-SHA256
  CRC over `machineId+keyId`, `API_KEY_SECRET` env or default
  `endpoint-proxy-api-key-secret` — `src/shared/utils/apiKey.js` lines
  3-39). `accessAllow` stores normalized JSON array.
- **Outputs**: key objects with `access: {restricted, allow[]}`.
- **Side effects**: create requires `machineId` (throws otherwise, line 40).
- **Dependencies**: `uuid`, `apiKey.js`, `keyAccess.js`, bcrypt-free.
- **Error cases**: missing machineId → throw; invalid access input →
  `{ok:false,error}` → HTTP 400.
- **Edge cases**: corrupt `accessAllow` JSON on a restricted key → parses to
  `[]` → key can call nothing (fail closed, keyAccess.js 33-46);
  unrestricted keys ignore `accessAllow`.
- **Test evidence**: `tests/unit/key-access.test.js`,
  `key-access-handlers.test.js`, `key-access-migration.test.js`,
  `usage-api-key-attribution.test.js`.
- **OpenProxy comparison**: OpenProxy uses HMAC API keys
  (`src/server/auth`, AGENTS.md "HMAC API keys") and adds
  `monthly_budget_usd` column — INTENTIONAL_CHANGE; verify key format
  compatibility is NOT required (OpenProxy keys are not `sk-` format).
- **Rust migration requirements**: exact `access` validation rules
  (max 200 entries, 256 chars, reject-not-repair) and fail-closed column
  decode; decide whether to keep `sk-` key format or adopt OpenProxy HMAC
  format — flag as open question.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether Rust must keep `sk-{machineId}-{keyId}-
  {crc}` format for CLI/dashboard compat or may switch to OpenProxy's
  format (likely INTENTIONAL_CHANGE — needs owner decision).

### DB-DATA-10 — Table: `combos`

- **Columns**: `id TEXT PRIMARY KEY`, `name TEXT UNIQUE NOT NULL`, `kind
  TEXT`, `models TEXT NOT NULL` (JSON array), `createdAt`, `updatedAt`.
- **Index**: `idx_combo_name(name)`.
- **Purpose**: named model chains (fallback/round-robin/fusion/smart).
- **Source**: `src/lib/db/schema.js` lines 93-103;
  `src/lib/db/repos/combosRepo.js`.
- **Trigger**: `/api/combos*` CRUD.
- **Inputs**: `{name, kind, models[]}`.
- **Processing**: JSON `models` column; name uniqueness enforced by UNIQUE
  constraint + route-level pre-check (`/api/combos` routes).
- **Outputs**: combo objects; `getComboByName` used by request routing.
- **Side effects**: API layer calls `resetComboRotation(name)` on
  PUT/DELETE (`combos/[id]/route.js` 53-54, 74).
- **Dependencies**: adapter, uuid.
- **Error cases**: duplicate name → route 400 (pre-check) or SQLite
  constraint error.
- **Edge cases**: `kind` nullable; `models` defaults `[]`.
- **Test evidence**: `tests/unit/combo-*.test.js` (many).
- **OpenProxy comparison**: OpenProxy `combos` table adds a `data TEXT NOT
  NULL DEFAULT '{}'` column (`schema.rs` 118-131) — additive, INTENTIONAL_CHANGE.
- **Rust migration requirements**: UNIQUE name; rotation-reset hook on
  rename/delete.
- **Verification status**: VERIFIED.
- **Unresolved questions**: semantics of `kind` values — see core-engine
  combo spec.

### DB-DATA-11 — Table: `kv` (generic scoped store)

- **Columns**: `scope TEXT NOT NULL`, `key TEXT NOT NULL`, `value TEXT NOT
  NULL`, `PRIMARY KEY (scope, key)`.
- **Index**: `idx_kv_scope(scope)`.
- **Scopes in use**: `modelAliases` (key=fullModel `provider/model`,
  value=alias string), `customModels` (key=`{providerAlias}|{id}|{type}`,
  value=model object JSON), `mitmAlias` (key=tool name, value=mappings
  object), `pricing` (key=provider, value={model:pricing} object),
  `disabledModels` (key=providerAlias, value=[modelIds]), plus legacy-import
  scopes.
- **Source**: `src/lib/db/schema.js` lines 104-112;
  `src/lib/db/helpers/kvStore.js` (`makeKv`); consumers:
  `aliasRepo.js`, `pricingRepo.js`, `disabledModelsRepo.js`.
- **Trigger**: model alias/custom/disabled/pricing mutations.
- **Inputs**: scope+key+JSON value.
- **Processing**: upsert `ON CONFLICT(scope,key)`; `setMany` wraps in
  transaction (kvStore.js 22-29).
- **Outputs**: parsed JSON values.
- **Side effects**: none beyond rows; pricing cache invalidated by repo.
- **Dependencies**: adapter, jsonCol helpers.
- **Error cases**: corrupt JSON → fallback value (usually null/[]).
- **Edge cases**: `customModels` key embeds `|` separator — ids containing
  `|` would collide (no escaping observed — flag).
- **Test evidence**: `key-access-migration.test.js` (kv migration path),
  model/custom tests.
- **OpenProxy comparison**: `kv` table identical (`schema.rs` 135-147);
  OpenProxy ADDS a dedicated `disabledModels(provider, model)` table
  (`schema.rs` 149-156) instead of kv scope — INTENTIONAL_CHANGE to verify.
- **Rust migration requirements**: preserve scope/key/value semantics for
  migration of existing DBs; decide kv-scope vs dedicated table for
  disabledModels.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether `mitmAlias` scope is still written at
  this commit (repo exists; writers in cli-tools/mitm modules — out of
  scope).

### DB-DATA-12 — Tables: `usageHistory` & `usageDaily`

- **`usageHistory` columns**: `id INTEGER PRIMARY KEY AUTOINCREMENT`,
  `timestamp TEXT NOT NULL`, `provider TEXT`, `model TEXT`,
  `connectionId TEXT`, `apiKey TEXT`, `endpoint TEXT`,
  `promptTokens INTEGER DEFAULT 0`, `completionTokens INTEGER DEFAULT 0`,
  `cost REAL DEFAULT 0`, `status TEXT`, `tokens TEXT` (JSON), `meta TEXT`
  (JSON, always `{}` on write).
- **`usageHistory` indexes**: `idx_uh_ts(timestamp DESC)`,
  `idx_uh_provider`, `idx_uh_model`, `idx_uh_conn`.
- **`usageDaily`**: `dateKey TEXT PRIMARY KEY` (local `YYYY-MM-DD`),
  `data TEXT NOT NULL` (JSON daily rollup with `byProvider/byModel/
  byAccount/byApiKey/byEndpoint` counters).
- **Purpose**: append-only request usage log + per-day aggregate rollup.
- **Source**: `src/lib/db/schema.js` lines 113-141;
  writes: `src/lib/db/repos/usageRepo.js` `saveRequestUsage` 243-316,
  `aggregateEntryToDay` 65-100; reads: `getUsageStats` 348-673,
  `getChartData` 675-775, `getUsageHistory` 318-336.
- **Trigger**: every completed upstream request (writer call sites in
  `open-sse`/`src/sse` — outside this scope); dashboard reads.
- **Inputs**: `{timestamp, provider, model, connectionId, apiKey, endpoint,
  tokens, status, cost}`.
- **Processing**: dedup check by exact match on
  timestamp/provider/model/connectionId/apiKey/promptTokens/completionTokens
  (usageRepo.js 259-274); if match exists only backfills missing `endpoint`
  (277-280). Insert + daily rollup upsert + `_meta.totalRequestsLifetime`
  increment in ONE transaction (258-307). Cost computed via
  `calculateCostFromTokens` + pricing repo (136-152).
- **Outputs**: rows; `apiKey` masked on read (`maskApiKey` 6-12: first 8 +
  `***` + last 4 chars).
- **Side effects**: in-memory ring buffer (cap 50), stats emitter events
  (`scheduleStatsEvent`), pending counters.
- **Dependencies**: `pricingRepo`, `open-sse/providers/pricing.js`,
  connections/apiKeys/nodes repos for display names.
- **Error cases**: whole write wrapped in try/catch → logs
  `Failed to save usage stats` and swallows (313-315) — usage loss is
  silent.
- **Edge cases**: `tokens` accepts `prompt_tokens|input_tokens` and
  `completion_tokens|output_tokens` shapes (251-252, 66-68); no apiKey →
  bucket `"local-no-key"`; period `24h`/`today` read live history, other
  periods read `usageDaily` (450); `lastUsed` overlay scans only last
  `max(period, 2d)` window (548-576).
- **Test evidence**: `tests/unit/db-sqlite-vs-lowdb.test.js`,
  `usage-*.test.js`, `synthetic-usage.test.js`,
  `*-usage-persistence.test.js`.
- **OpenProxy comparison**: OpenProxy `usageHistory` adds RTK columns
  `bytesBefore/bytesAfter/bytesSaved/imagePrompts`
  (`schema.rs` 158-181) — INTENTIONAL_CHANGE; `usageDaily` same shape.
  OpenProxy mod.rs notes retention: history pruned at 30 days, daily rollup
  kept 90 (`src/db/mod.rs` `retain_rolled_up_days`) — 9router shows NO
  retention pruning in usageRepo; verify whether 9router prunes elsewhere
  (UNKNOWN — possible gap).
- **Rust migration requirements**: identical dedup + atomic 3-write
  transaction; daily rollup JSON shape must match for stats parity;
  masked apiKey on reads.
- **Verification status**: VERIFIED (write/read paths); PARTIAL on
  retention (no pruning found in this module — see unresolved).
- **Unresolved questions**: does 9router prune `usageHistory`/`requestDetails`
  anywhere (cron/cleanup)? `requestDetails` is pruned to
  `observabilityMaxRecords` (default 1000) on each flush
  (`requestDetailsRepo.js` 127-133); `usageHistory` pruning not found.

### DB-DATA-13 — Table: `requestDetails`

- **Columns**: `id TEXT PRIMARY KEY`, `timestamp TEXT NOT NULL`, `provider
  TEXT`, `model TEXT`, `connectionId TEXT`, `status TEXT`, `data TEXT NOT
  NULL` (full JSON record incl. request/response payloads).
- **Indexes**: `idx_rd_ts`, `idx_rd_provider`, `idx_rd_model`,
  `idx_rd_conn` (all timestamp DESC / equality).
- **Purpose**: observability/request log, excluded from safety backups
  (`backup.js` `BACKUP_EXCLUDE_TABLES`, line 17).
- **Source**: `src/lib/db/schema.js` lines 142-158;
  `src/lib/db/repos/requestDetailsRepo.js` (whole file).
- **Trigger**: `saveRequestDetail(detail)` when observability enabled.
- **Inputs**: detail object `{provider, model, connectionId, status,
  latency, tokens, request, providerRequest, providerResponse, response,
  pxpipe}`.
- **Processing**: in-memory `writeBuffer`; flush when `batchSize` (default
  20) reached or after `flushIntervalMs` (default 5000); flush drains whole
  buffer in one transaction; per-item JSON fields truncated to
  `maxJsonSize` (default 5 KiB → `{_truncated,_originalSize,_preview}`);
  sensitive headers stripped (`sanitizeHeaders` 61-69 removes
  authorization/x-api-key/cookie/token/api-key); upsert by id; prune oldest
  rows beyond `maxRecords` (default 1000) by timestamp ASC (88-141).
- **Outputs**: rows; `getRequestDetails` paginates (page/pageSize≤ enforced
  at API layer); `getDistinctProviders`.
- **Side effects**: process exit handlers flush buffer (`beforeExit`,
  `SIGINT`, `SIGTERM`, `exit` — 207-224).
- **Dependencies**: `getSettings` (config, cached 5 s), env overrides
  `ENABLE_REQUEST_LOGS`, `OBSERVABILITY_*`.
- **Error cases**: flush errors logged, buffer continues; disabled config →
  `saveRequestDetail` returns immediately (145).
- **Edge cases**: id format `{ISO ts}-{rand6}-{sanitizedModel}`
  (73-78); `ENABLE_REQUEST_LOGS` env takes precedence over UI setting
  (18-35).
- **Test evidence**: request-detail tests under `tests/unit`.
- **OpenProxy comparison**: same table (`schema.rs` 205-231); OpenProxy
  keeps it in backups? — check `src/db/backups.rs` exclusion list.
- **Rust migration requirements**: buffered batch writer with identical
  config resolution order (env > settings > defaults), truncation shape,
  header sanitization, max-records prune, shutdown flush.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact precedence when both
  `ENABLE_REQUEST_LOGS` and `enableObservability` are set (code: env var
  presence short-circuits to env value only — VERIFIED by reading 18-43).

### DB-DATA-14 — Index & constraint inventory

- **Description**: All indexes are `CREATE INDEX IF NOT EXISTS` declared in
  `TABLES[*].indexes` and re-applied by `syncSchemaFromTables` on every
  boot (idempotent). No FOREIGN KEY constraints exist despite
  `PRAGMA foreign_keys=ON`. Uniqueness: `apiKeys.key` UNIQUE,
  `combos.name` UNIQUE, `kv` composite PK, `settings.id` CHECK=1,
  `usageDaily.dateKey` PK, `_meta.key` PK.
- **Source**: `src/lib/db/schema.js` (whole file);
  `src/lib/db/migrate.js` `syncSchemaFromTables` 79-109.
- **Trigger**: boot.
- **Inputs**: none.
- **Processing**: `PRAGMA table_info` diff → `ALTER TABLE ADD COLUMN`
  (PRIMARY KEY/UNIQUE stripped from added column defs, lines 91-94).
- **Outputs**: schema brought to declarative state.
- **Side effects**: DDL on existing DBs.
- **Dependencies**: adapter.
- **Error cases**: column add failure → warn and continue (98-100); index
  failure → silent (106).
- **Edge cases**: cannot add UNIQUE/PK via sync — such changes require a
  versioned migration file (comment lines 19-20, 89-90).
- **Test evidence**: `tests/unit/db-migration-chain.test.js`,
  `db-sqlite-vs-lowdb.test.js`.
- **OpenProxy comparison**: OpenProxy ported this mechanism —
  `src/db/sqlite/migrations.rs` + `DECLARED_COLUMNS` in `schema.rs` 233+.
- **Rust migration requirements**: same additive-sync semantics; document
  that destructive changes need explicit migrations.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.
