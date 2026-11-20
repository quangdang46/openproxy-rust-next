# Persistence — Drivers, Migrations, Repos, Export/Import

How 9Router opens SQLite, migrates schema, imports legacy JSON, takes
safety backups, and exposes per-entity repository functions.
Reference: 9Router @ `1855aa4`, `src/lib/db/`.

---

### DB-PERS-01 — Adapter driver chain & singleton

- **Description**: `getAdapter()` lazily initializes ONE adapter per
  process, cached on `global._dbAdapter` (survives Next.js dev hot-reload).
  Candidate order: `bun:sqlite` (Bun only) → `better-sqlite3` (Node <24
  only; skipped on Bun and Node ≥24 because the native addon SIGSEGVs on
  load — a crash try/catch cannot recover) → `node:sqlite` (Node ≥22.5,
  skipped on Bun) → `sql.js` (pure JS/WASM, always works). First success
  wins; all failing → throw `[DB] No SQLite driver available`. After
  selection the adapter is wrapped by `withNullByteSafeParams` which strips
  `\0` from every string bind param (`stripNullBytes`). Then
  `runMigrationOnce(adapter)` runs before the adapter is returned.
- **Source**: `src/lib/db/driver.js` — state lines 4-6, try* functions
  8-58, `withNullByteSafeParams` 74-82, `initAdapter` 84-105,
  `getAdapter`/`getAdapterSync` 107-116;
  `src/lib/db/helpers/nullBytes.js` whole file.
- **Trigger**: first `await getAdapter()` (any repo call) or
  `getAdapterSync()` after init.
- **Inputs**: `DATA_FILE` path; runtime (`process.versions.bun/node`).
- **Processing**: sequential driver probes; each probe catches and warns.
- **Outputs**: adapter `{run, get, all, exec, transaction, checkpoint,
  close, driver, raw}`.
- **Side effects**: creates dirs, opens/creates `data.sqlite`, runs
  pragmas + migrations; logs `[DB] Driver: ... | file: ...` once.
- **Dependencies**: `paths.js`, `migrate.js`, adapter modules.
- **Error cases**: all drivers fail → throw; `getAdapterSync` before init →
  throw.
- **Edge cases**: concurrent first calls share `state.initPromise`
  (single-flight). better-sqlite3 skipped on Node ≥24 due to SIGSEGV —
  node:sqlite must exist there (Node ≥22.5). sql.js persists via debounced
  `fs.writeFileSync` (100 ms, `sqljsAdapter.js` SAVE_DEBOUNCE_MS).
- **Test evidence**: `tests/unit/db-driver-chain.test.js`,
  `db-null-byte-params.test.js`, `db-benchmark.test.js`,
  `db-concurrent.test.js`.
- **OpenProxy comparison**: N/A conceptually — Rust uses `rusqlite`
  (bundled) single driver, `src/db/sqlite/mod.rs`. No driver chain needed.
- **Rust migration requirements**: single rusqlite connection pool; strip
  NUL bytes (or reject) at bind boundary equivalently; WAL pragmas.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether sql.js `checkpoint()` is called on
  shutdown anywhere (adapter exposes it; caller not traced — UNKNOWN).

### DB-PERS-02 — Adapter API surface & transaction semantics

- **Description**: Uniform adapter interface: `run(sql, params)` →
  `{changes, lastInsertRowid}`; `get`/`all` → row/rows; `exec(sql)`;
  `transaction(fn)`; `checkpoint()`; `close()`.
  Transaction implementations differ per driver: better-sqlite3 uses its
  native `db.transaction(fn)()`; bun:sqlite similar; **node:sqlite has no
  transaction wrapper → implemented via `SAVEPOINT sp_<rand>` +
  `RELEASE`/`ROLLBACK TO`** (supports nesting); sql.js presumably BEGIN/
  COMMIT (check `sqljsAdapter.js` tail — PARTIAL).
- **Source**: `src/lib/db/adapters/betterSqliteAdapter.js` line 47;
  `nodeSqliteAdapter.js` lines 64-77; `bunSqliteAdapter.js` lines 51-53;
  `sqljsAdapter.js` (transaction impl not fully read — mark PARTIAL).
- **Trigger**: repo functions wrap multi-statement writes in
  `db.transaction(() => {...})`.
- **Inputs**: synchronous `fn` — IMPORTANT: all adapter calls are
  synchronous; `db.transaction` is sync (better-sqlite3/node:sqlite/bun are
  sync drivers). Async work inside `fn` would not be awaited — repos are
  careful to keep `fn` sync.
- **Processing**: BEGIN (or SAVEPOINT) → fn → COMMIT / ROLLBACK.
- **Outputs**: fn's return value.
- **Side effects**: atomic multi-write.
- **Dependencies**: driver.
- **Error cases**: fn throws → rollback → rethrow (node:sqlite also
  releases savepoint in catch).
- **Edge cases**: nested `transaction` calls — better-sqlite3 supports
  nested via savepoints internally; node:sqlite explicit savepoints;
  sql.js behavior UNKNOWN.
- **Test evidence**: `db-concurrent.test.js`, `db-migration-chain.test.js`.
- **OpenProxy comparison**: Rust: rusqlite `Connection::transaction`
  (supports nesting via savepoints) — map `db.transaction(fn)` to that;
  keep callbacks synchronous.
- **Rust migration requirements**: all multi-write repo ops must run in a
  single SQLite transaction; no `.await` inside transaction closures.
- **Verification status**: VERIFIED (better/node/bun); PARTIAL (sql.js
  transaction impl not read in full).
- **Unresolved questions**: sql.js `transaction` implementation details;
  whether any caller relies on nested transactions across repo boundaries
  (e.g. `provider-nodes/[id]` DELETE calls `deleteProviderConnectionsByProvider`
  + `deleteProviderNode` — each its own transaction, NOT atomic together —
  VERIFIED non-atomic at route level).

### DB-PERS-03 — Migration runner (`runMigrationOnce`)

- **Description**: Boot-time sequence (all synchronous once adapter
  exists):
  1. `WeakSet` guard — runs once per adapter instance.
  2. `isFreshDb` = `_meta` empty/missing.
  3. `pruneOldBackups()` every boot.
  4. Ensure `_meta` table; read `backupSchemaVersion` from `_meta`.
  5. If non-fresh AND stored `backupSchemaVersion < SCHEMA_VERSION` →
     `backupDbLite` into `backups/schema-{old}-to-{new}-{ver}-{ts}/` then
     prune.
  6. `runVersionedMigrations`: apply each `MIGRATIONS` entry with
     `version > schemaVersion`, each in its own transaction, stamping
     `_meta.schemaVersion`.
  7. `syncSchemaFromTables`: create missing tables, `ALTER TABLE ADD
     COLUMN` for missing declared columns (PRIMARY KEY/UNIQUE stripped),
     re-apply indexes (idempotent).
  8. Stamp `_meta.backupSchemaVersion = SCHEMA_VERSION`.
  9. Legacy JSON import (only if DB was fresh at entry AND no
     `.migrated-from-json` marker AND any legacy file parses): backup all
     legacy files into `backups/migrate-from-json-*`, run
     `importLegacyMain/Usage/Disabled/Details` inside ONE transaction,
     stamp `appVersion`, `backupSchemaVersion`, `migratedAt`; on
     `MigrationAborted` (row-count mismatch) rollback, keep legacy files,
     return without marker → retried next boot. On success write marker
     file `DB_DIR/.migrated-from-json`.
  10. Track `appVersion` in `_meta` (informational only).
- **Source**: `src/lib/db/migrate.js` — `runMigrationOnce` 216-297,
  `isFreshDb` 46-54, `runVersionedMigrations` 57-76,
  `syncSchemaFromTables` 79-109, legacy importers 112-213,
  `importWithAssertion` 28-39, `MigrationAborted` 19-25;
  `src/lib/db/migrations/index.js`, `001-initial.js`.
- **Trigger**: first `getAdapter()` per process.
- **Inputs**: existing `data.sqlite` (or none), legacy JSON files, env.
- **Processing**: see steps above.
- **Outputs**: migrated DB; optional backup dir; marker file.
- **Side effects**: DDL, file copies, marker write, console logs.
- **Dependencies**: `schema.js`, `migrations/`, `backup.js`, `paths.js`,
  `version.js` (`getAppVersion` reads `package.json` version, cached).
- **Error cases**: `MigrationAborted` → warn + return (retry next boot);
  other errors propagate → adapter init fails → all DB ops fail.
- **Edge cases**: fresh DB skips legacy import marker check ordering —
  `fresh` captured BEFORE `_meta` stamping (comment 220-222); legacy JSON
  parse failure → `readJsonSafe` returns null → treated as absent;
  app-version bumps alone do NOT trigger backups (comment 292-293).
- **Test evidence**: `tests/unit/db-migration-chain.test.js`,
  `db-sqlite-vs-lowdb.test.js`, `key-access-migration.test.js`.
- **OpenProxy comparison**: OpenProxy ported this —
  `src/db/sqlite/migrations.rs` (versioned migrations +
  `sync_schema_from_tables` via `DECLARED_COLUMNS`), `src/db/backups.rs`.
  OpenProxy also imports legacy `db.json` (`src/db/mod.rs`
  `import_legacy_json`) — verify parity of marker/backup semantics.
- **Rust migration requirements**: identical ordering guarantees —
  backup BEFORE schema mutation; versioned migrations each in a
  transaction; additive sync idempotent; legacy import atomic with
  row-count assertion and retry-on-abort.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether OpenProxy implements the
  `.migrated-from-json` marker and `MigrationAborted` retry semantics —
  check `src/db/sqlite/import.rs`.

### DB-PERS-04 — Safety backups (`backup.js`)

- **Description**: `KEEP_BACKUPS = 3`; `BACKUP_EXCLUDE_TABLES =
  ["requestDetails"]`. `makeBackupDir(label)` →
  `backups/{label}-{appVersion}-{YYYYMMDD-HHMMSS}/`. `backupFile` copies a
  file. `backupDbLite(adapter, dir)` ATTACHes a new empty sqlite file as
  `bak`, recreates every table except excluded ones via rewritten
  `CREATE TABLE bak.<name>` (from `sqlite_master`), copies rows inside a
  transaction, DETACHes. `pruneOldBackups` keeps newest 3 dirs by mtime.
  No automated restore — manual copy-back only (comment lines 4-5).
- **Source**: `src/lib/db/backup.js` whole file (75 lines).
- **Trigger**: pre-schema-change backup and pre-legacy-import backup
  (migrate.js 237-239, 265-267); `pruneOldBackups` every boot.
- **Inputs**: adapter, label.
- **Processing**: see description.
- **Outputs**: backup directory containing `data.sqlite` (lite) and/or
  copied legacy JSON files.
- **Side effects**: filesystem writes; deletes old backup dirs.
- **Dependencies**: `paths.js`, `version.js`.
- **Error cases**: backup failure during schema change → warn, continue
  (migrate.js 241-243); during legacy import → propagates? (inside try at
  268 — actually `backupFile` calls are before the try at line 268? No:
  lines 265-266 run before `adapter.transaction` try — a throw there
  propagates and aborts migration. PARTIAL — re-check if needed).
- **Edge cases**: `requestDetails` excluded → backups stay small;
  `sqlite_%` internal tables excluded.
- **Test evidence**: indirectly via migration tests.
- **OpenProxy comparison**: `src/db/backups.rs` (601 lines — richer;
  likely scheduled/verified backups — INTENTIONAL_CHANGE candidate).
- **Rust migration requirements**: keep-3 pruning; exclude requestDetails
  unless OpenProxy intentionally includes it.
- **Verification status**: VERIFIED.
- **Unresolved questions**: OpenProxy backup trigger cadence/retention —
  out of scope, note for `08-differences`.

### DB-PERS-05 — `exportDb` / `importDb` (settings/database API payload)

- **Description**: `exportDb()` reads ALL tables and returns a plain JSON
  object `{settings, providerConnections, providerNodes, proxyPools,
  apiKeys, combos, modelAliases, customModels, mitmAlias, pricing}` —
  entity rows rehydrated from column+JSON split; `apiKeys` include `access`
  object. NOTE: `usageHistory`, `usageDaily`, `requestDetails`, `_meta`
  are NOT exported. `importDb(payload)` validates payload is a non-array
  object, then in ONE transaction: DELETEs all rows from settings,
  providerConnections, providerNodes, proxyPools, apiKeys, combos and kv
  scopes `('modelAliases','customModels','mitmAlias','pricing')` (keeps
  `_meta`, `usageHistory`, `usageDaily`, `requestDetails`, `disabledModels`
  kv scope!), then INSERT OR REPLACEs from payload. Per-key `access`
  validated via `validateKeyAccessInput` — malformed → throw → whole
  import rolls back. Returns `exportDb()` result.
- **Source**: `src/lib/db/index.js` — `exportDb` 73-96, `importDb`
  98-177.
- **Trigger**: `GET/POST /api/settings/database` (dashboard-api spec).
- **Inputs**: export → none; import → payload object (minus `password`
  field stripped at route).
- **Processing**: full-table SELECTs; transaction with DELETE+INSERTs.
- **Outputs**: export → JSON payload; import → re-exported payload.
- **Side effects**: wipes config tables on import; `_meta` preserved;
  `disabledModels` kv scope NOT wiped (asymmetry — imported payload has
  no disabledModels field, so existing disabled models survive import —
  likely intentional or a gap; flag).
- **Dependencies**: all repos' table shapes, `keyAccess.js`.
- **Error cases**: non-object payload → throw `Invalid database payload`;
  bad `access` → throw with key id; route maps to 400.
- **Edge cases**: `isActive === false ? 0 : 1` normalization; missing
  timestamps default to `new Date().toISOString()`; `authType` defaults
  `"oauth"`; `testStatus` defaults `"unknown"`.
- **Test evidence**: `key-access-migration.test.js` (import access path).
- **OpenProxy comparison**: OpenProxy has `src/db/sqlite/export.rs` +
  `import.rs` — verify payload shape parity (it must interoperate or the
  difference must be documented).
- **Rust migration requirements**: byte-compatible export shape if CLI
  `db export/import` parity is required; same wipe set; same access
  validation.
- **Verification status**: VERIFIED.
- **Unresolved questions**: `disabledModels` scope survives import —
  intentional? Also `usageHistory`/`requestDetails` never exported —
  confirmed by code (not in SELECT list).

### DB-PERS-06 — Repository: settings (`settingsRepo.js`)

- **Description**: `getSettings()` = `readRaw()` (SELECT data WHERE id=1)
  + `mergeWithDefaults`. `DEFAULT_SETTINGS` (lines 7-70) defines ~40 keys:
  cloud/tunnel/tailscale flags, `stickyRoundRobinLimit:3`,
  `providerStrategies:{}`, `quotaVisibility:{}`, `comboStrategy:
  "fallback"`, `comboStickyRoundRobinLimit:1`, `comboStrategies:{}`,
  `capacityAdapter` (vision/pdf/audioInput/videoInput sub-objects),
  `requireLogin:true`, `requireApiKey:true`, `tunnelDashboardAccess:true`,
  `authMode:"password"`, `ssoType:"oidc"`, OIDC fields, SAML fields,
  observability fields, outbound proxy fields, `mitmRouterBaseUrl`,
  `dnsToolEnabled:{}`, `rtkEnabled:true`, headroom fields, caveman/ponytail
  savers, `customPrompt*`, pxpipe fields, `providerOverrides:{}`.
  `mergeWithDefaults` quirks: `outboundProxyEnabled` auto-true when
  `outboundProxyUrl` non-empty (82-93); capacityAdapter model id rename
  `oc/mimo-v2.5-free` → `oc/mimo-v2.6-flash-free` (94-103).
  `updateSettings(updates)` = read-merge-write in transaction; returns
  merged. `isCloudEnabled`, `getCloudUrl` (settings.cloudUrl →
  `CLOUD_URL` → `NEXT_PUBLIC_CLOUD_URL`), `exportSettings` (raw, no
  defaults).
- **Source**: `src/lib/db/repos/settingsRepo.js` whole file.
- **Trigger**: nearly every request path reads settings.
- **Inputs**: partial settings object.
- **Processing**: shallow merge `{...current, ...updates}` — nested objects
  REPLACED wholesale, not deep-merged.
- **Outputs**: merged settings.
- **Side effects**: DB write on update.
- **Dependencies**: adapter, jsonCol.
- **Error cases**: none specific; corrupt JSON → `{}`.
- **Edge cases**: shallow merge means PATCH `{comboStrategies:{x:1}}`
  wipes other comboStrategies keys unless caller sends full object —
  VERIFIED behavior (route passes body straight through).
- **Test evidence**: settings-related unit tests.
- **OpenProxy comparison**: OpenProxy settings handling in
  `src/server/api/settings_payload_rules.rs` + `src/types` — verify
  defaults parity.
- **Rust migration requirements**: identical DEFAULT_SETTINGS, shallow
  merge semantics, the two merge quirks (outbound proxy, mimo rename —
  the rename is a data migration hack; flag for removal decision).
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether OpenProxy already dropped the mimo
  rename hack (likely — check `settings_payload_rules.rs`).

### DB-PERS-07 — Repository: providerConnections (`connectionsRepo.js`)

- **Description**: CRUD + dedup + priority management. Key behaviors:
  - `getProviderConnections({provider,isActive})` → sorted by
    `priority||999` asc.
  - `createProviderConnection(data)`: inside transaction — dedup scan:
    oauth+email → identity match rules (codex requires equal
    `chatgptAccountId`; workspace providers compare workspace-id
    presence; others compare `providerSpecificData.username` with
    bare-email fallback only when BOTH lack username); apikey+name →
    match on `(provider, authType='apikey', name)`; access_token → never
    dedup. Existing match → `allowOverwrite===false` throws
    `PROVIDER_NAME_CONFLICT` (with `existingId`/`existingName`), else
    merge-update with health reset. New → `id=uuid4`, name derivation
    (`deriveConnectionName`: github → githubLogin/githubEmail/email/
    githubName/fallback; oauth/access_token without name →
    `Account {poolSize+1}`), `priority = MAX(priority)+1` (SQL aggregate),
    `isActive` default true, OPTIONAL_FIELDS copied, timestamps now.
    NO reorder on insert (deliberate, comment 250-255).
  - `updateProviderConnection(id,data)`: transaction; merge
    `{...existing,...data,updatedAt:now}`; if `data.priority` present →
    `reorderInTx(provider)` normalizes priorities to contiguous 1..N
    sorted by (priority, updatedAt desc).
  - `deleteProviderConnection`: transaction; delete + reorderInTx.
  - `deleteProviderConnectionsByProvider`: count-then-delete (NOT in
    transaction — count and delete are separate statements, lines
    292-297).
  - `reorderProviderConnections(providerId)`: transaction wrapper.
  - `cleanupProviderConnections`: transaction; strips null/undefined
    OPTIONAL_FIELDS and empty `providerSpecificData` from all rows.
  - `resetHealthStateOnActivation`: when patch sets `testStatus==="active"`,
    clears `lastError/lastErrorAt/errorCode/rateLimitedUntil/
    backoffLevel` and all `modelLock_*` keys.
- **Source**: `src/lib/db/repos/connectionsRepo.js` whole file (333 lines).
- **Trigger**: provider CRUD APIs, OAuth flows, token refresh, health
  updates, combo execution reads.
- **Inputs**: connection data objects.
- **Processing**: see description; row↔object mapping keeps unknown
  fields inside `data` JSON.
- **Outputs**: connection objects / booleans / counts.
- **Side effects**: priority renumbering; health-state resets.
- **Dependencies**: uuid, adapter.
- **Error cases**: `PROVIDER_NAME_CONFLICT`; row-not-found → null/false.
- **Edge cases**: isActive stored 0/1 ↔ boolean; `priority||999` sort
  treats NULL as lowest priority? No — NULL→999 sorts LAST (line 101).
- **Test evidence**: `db-concurrent.test.js`, provider tests,
  `compatible-provider-connections.test.js`.
- **OpenProxy comparison**: OpenProxy repo layer under
  `src/db/sqlite/repo/` — verify dedup rules ported (this is a known bug-
  farm area; AGENTS.md says avoid copying JS bugs blindly — the dedup
  rules encode FIXES, keep them).
- **Rust migration requirements**: exact dedup predicate logic, conflict
  error shape `{code, existingId, existingName}`, transaction scope,
  reorder trigger conditions.
- **Verification status**: VERIFIED.
- **Unresolved questions**: writers of `modelLock_*`, `backoffLevel`,
  `rateLimitedUntil` (health module — other spec area); whether
  `globalPriority` participates in ordering anywhere (stored but sort key
  is `priority` only — flag).

### DB-PERS-08 — Repository: apiKeys / combos / nodes / proxyPools / aliases / disabledModels / pricing / requestDetails / usage

Condensed per-repo contracts (all VERIFIED by direct reads):

- **apiKeysRepo** (`apiKeysRepo.js`): `getApiKeys` ORDER BY createdAt ASC;
  `createApiKey(name, machineId)` throws without machineId, generates
  `sk-…` key, `access` unrestricted; `updateApiKey` transaction merges
  `{...rowToKey, ...data}` and rewrites all mutable columns incl.
  access columns; `deleteApiKey` by changes count; `validateApiKey` →
  isActive===1.
- **combosRepo** (`combosRepo.js`): list ORDER BY createdAt ASC;
  `createCombo` uuid+now; `updateCombo` transaction merge + updatedAt;
  `deleteCombo` by changes.
- **nodesRepo** (`nodesRepo.js`): upsert pattern; delete cascades
  `customModels` kv keys `{id}|%` in same transaction.
- **proxyPoolsRepo** (`proxyPoolsRepo.js`): upsert pattern; list sorted
  updatedAt desc.
- **aliasRepo** (`aliasRepo.js`): modelAliases kv scope; customModels
  composite key `{providerAlias}|{id}|{type}`; `addCustomModel` atomic
  upsert in transaction — existing row merges only provided fields
  (name/caps/transport), returns `added` bool; mitmAlias per-tool.
- **disabledModelsRepo** (`disabledModelsRepo.js`): scope `disabledModels`,
  key=providerAlias, value=[ids]; `disableModels` union-merge in
  transaction; `enableModels` removes ids; empty result → DELETE row;
  `enableModels(provider, [])` or non-array → deletes whole provider row.
- **pricingRepo** (`pricingRepo.js`): kv scope `pricing`, key=provider;
  `getPricing` merges user overrides over `PROVIDER_PRICING` constants
  with 5 s in-memory cache; `getPricingForModel` prefers user pricing then
  constant resolver; `updatePricing` per-provider read-merge-write in one
  transaction + cache invalidate; `resetPricing(provider[,model])` deletes
  model key or whole provider row (empty → delete row); `resetAllPricing`
  clears scope.
- **requestDetailsRepo** (`requestDetailsRepo.js`): covered in
  DB-DATA-13 — buffered writer, config cache 5 s, shutdown flush.
- **usageRepo** (`usageRepo.js`): covered in DB-DATA-12 plus in-memory
  state — see `state-management.md`.
- **Source**: files as named; lines cited in database-schema.md.
- **Trigger**: respective API routes / engine call sites.
- **Inputs/Outputs/Side effects**: per function signatures above.
- **Error cases**: repos generally return null/false/[] rather than throw;
  SQL errors propagate to callers (routes → 500).
- **Edge cases**: `updateApiKey` rewrites `key`/`machineId` columns from
  merged object — a partial update carrying stale fields could rewrite
  them (route only passes isActive/access — VERIFIED safe today, fragile
  contract).
- **Test evidence**: `tests/unit/*` per area.
- **OpenProxy comparison**: `src/db/sqlite/repo/` modules — each needs a
  parity check during migration.
- **Rust migration requirements**: mirror each function's transaction
  boundary and merge semantics exactly.
- **Verification status**: VERIFIED (all files read fully except
  usageRepo/stat internals covered in state-management.md).
- **Unresolved questions**: per-repo — none blocking; `getUsageStats`
  display-name resolution depends on connections/nodes/keys repos
  (documented in state-management.md).

### DB-PERS-09 — Shims & import graph

- **Description**: `src/lib/localDb.js`, `usageDb.js`,
  `disabledModelsDb.js`, `requestDetailsDb.js` are pure re-export shims to
  `src/lib/db/index.js`; `src/models/index.js` re-exports `localDb`
  (consumed as `@/models`). New code should import `@/lib/db/index.js`.
- **Source**: `src/lib/localDb.js`, `src/lib/usageDb.js` (7 lines),
  `src/lib/disabledModelsDb.js`, `src/lib/requestDetailsDb.js`,
  `src/models/index.js`.
- **Trigger**: module import.
- **Inputs/Outputs**: n/a.
- **Side effects**: none (re-exports).
- **Dependencies**: `src/lib/db/index.js`.
- **Error cases**: none.
- **Edge cases**: dual import paths mean both resolve to same module
  instance (ESM) — state singletons shared.
- **Test evidence**: n/a.
- **OpenProxy comparison**: N/A — Rust has one module tree.
- **Rust migration requirements**: single canonical data layer; no shim
  layer needed.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.
