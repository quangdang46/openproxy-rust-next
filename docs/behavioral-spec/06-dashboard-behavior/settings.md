# Settings Management

The `settings` table (single-row JSON blob) and everything that reads,
writes, or reacts to it. Reference: 9Router @ `1855aa4`.
Persistence mechanics: `05-data-behavior/persistence.md` DB-PERS-06.
API surface: `06-dashboard-behavior/dashboard-api.md` DASH-04.

---

### SET-01 — Settings document model

- **Description**: One row (`id=1`, `CHECK (id=1)`) in table `settings`,
  `data` column = JSON object. Reads merge stored JSON over
  `DEFAULT_SETTINGS` (shallow). Writes are read-merge-write inside a
  transaction: `{...current, ...updates}` — nested objects are replaced
  wholesale, never deep-merged.
- **Source**: `src/lib/db/schema.js` 28-33;
  `src/lib/db/repos/settingsRepo.js` — `DEFAULT_SETTINGS` 7-70,
  `readRaw` 72-76, `mergeWithDefaults` 79-105, `getSettings` 107-110,
  `updateSettings` 113-126.
- **Trigger**: any `getSettings()`/`updateSettings()` call.
- **Inputs**: partial settings object.
- **Processing**: see description.
- **Outputs**: merged settings object.
- **Side effects**: DB upsert on write.
- **Dependencies**: adapter, jsonCol.
- **Error cases**: corrupt `data` JSON → `parseJson` → `{}` → defaults
  only (silent).
- **Edge cases**: absent row → defaults; unknown keys pass through both
  directions (forward-compatible).
- **Test evidence**: unit tests touching settings.
- **OpenProxy comparison**: `src/db/sqlite/schema.rs` 27-31 (same table);
  settings rules in `src/server/api/settings_payload_rules.rs`.
- **Rust migration requirements**: identical merge semantics; keep
  unknown-key passthrough.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### SET-02 — `DEFAULT_SETTINGS` inventory

- **Description**: Defaults defined in `settingsRepo.js` lines 7-70:
  | key | default |
  |---|---|
  | cloudEnabled | false |
  | tunnelEnabled | false |
  | tunnelUrl | "" |
  | tunnelProvider | "cloudflare" |
  | tailscaleEnabled | false |
  | tailscaleUrl | "" |
  | stickyRoundRobinLimit | 3 |
  | providerStrategies | {} |
  | quotaVisibility | {} |
  | comboStrategy | "fallback" |
  | comboStickyRoundRobinLimit | 1 |
  | comboStrategies | {} |
  | capacityAdapter | {vision:{enabled:true,roundRobin:false,models:[]}, pdf:{enabled:false,…}, audioInput:{enabled:true,…}, videoInput:{enabled:false,…}} |
  | requireLogin | true |
  | requireApiKey | true |
  | tunnelDashboardAccess | true |
  | authMode | "password" |
  | ssoType | "oidc" |
  | oidcIssuerUrl / oidcClientId / oidcClientSecret | "" |
  | oidcScopes | "openid profile email" |
  | oidcLoginLabel | "Sign in with OIDC" |
  | samlEntryPoint / samlIssuer("urn:9router:sp") / samlCert | ""/"urn:9router:sp"/"" |
  | samlLoginLabel | "Sign in with SAML SSO" |
  | samlAttributeEmail / samlAttributeName | "email" / "name" |
  | enableObservability | false |
  | observabilityMaxRecords / BatchSize / FlushIntervalMs / MaxJsonSize | 1000 / 20 / 5000 / 5 |
  | outboundProxyEnabled / outboundProxyUrl / outboundNoProxy | false / "" / "" |
  | mitmRouterBaseUrl | `http://localhost:20128` (literal, NOT env) |
  | dnsToolEnabled | {} |
  | rtkEnabled | true |
  | headroomEnabled / headroomUrl / headroomCompressUserMessages / headroomTimeoutMs | false / env HEADROOM_URL‖localhost:8787 / false / 3000 |
  | cavemanEnabled / cavemanLevel | false / "full" |
  | ponytailEnabled / ponytailLevel | false / "full" |
  | customPromptEnabled / customPrompt | false / "" |
  | pxpipeEnabled / pxpipeAutoInstall / pxpipeMinChars / pxpipeTimeoutMs | false / true / 25000 / 15000 |
  | providerOverrides | {} |
- **Additional keys accepted but NOT in defaults** (observed in routes):
  `password` (bcrypt hash), `newPassword`/`currentPassword` (transient),
  `oidcClientSecret`, `claudeAutoPing`, `codexAutoPing`, `cloudUrl`,
  `connectionProxy*` (per-connection, not settings), `mitmSudoEncrypted`.
- **Source**: `src/lib/db/repos/settingsRepo.js` 7-70; route evidence
  `src/app/api/settings/route.js`, `providers/[id]/overrides/route.js`.
- **Trigger**: read merge.
- **Inputs**: stored JSON.
- **Processing**: `{...DEFAULT_SETTINGS, ...raw}` then per-key
  `=== undefined` fixups.
- **Outputs**: complete settings object.
- **Side effects**: none.
- **Dependencies**: env `HEADROOM_URL` evaluated at MODULE LOAD (line 5 —
  `const DEFAULT_HEADROOM_URL = process.env.HEADROOM_URL || …` is
  top-level, so env must be set before module import).
- **Error cases**: none.
- **Edge cases**: `mitmRouterBaseUrl` default is hardcoded port 20128 —
  does NOT follow `PORT` env (verify: literal string, no env lookup —
  VERIFIED potential bug/quirk).
- **Test evidence**: settings tests.
- **OpenProxy comparison**: OpenProxy settings defaults — diff required.
- **Rust migration requirements**: port the table verbatim; resolve
  HEADROOM_URL/PORT quirks deliberately.
- **Verification status**: VERIFIED.
- **Unresolved questions**: full runtime key set beyond defaults (grep
  `settings.` across src would enumerate — follow-up if needed);
  whether `mitmRouterBaseUrl` should derive from PORT (looks like a bug —
  flag).

### SET-03 — `mergeWithDefaults` quirks

- **Description**: Two non-trivial behaviors beyond plain defaults:
  1. `outboundProxyEnabled`: if stored value is `undefined` AND
     `outboundProxyUrl` is a non-empty trimmed string → forced `true`
     (backward compat for pre-flag installs).
  2. `capacityAdapter.*.models`: every entry equal to
     `"oc/mimo-v2.5-free"` is rewritten to `"oc/mimo-v2.6-flash-free"`
     on EVERY read (in-memory only — not persisted unless a write
     happens).
- **Source**: `src/lib/db/repos/settingsRepo.js` 79-105.
- **Trigger**: every `getSettings()`/`updateSettings()` return.
- **Inputs**: merged object.
- **Processing**: see description.
- **Outputs**: adjusted settings.
- **Side effects**: none (read-time transform).
- **Dependencies**: none.
- **Error cases**: none.
- **Edge cases**: rename applies to nested `capacityAdapter` only; other
  settings keys containing the old model id are NOT rewritten.
- **Test evidence**: none specific found.
- **OpenProxy comparison**: check whether OpenProxy kept the mimo rename
  (likely dropped — verify `settings_payload_rules.rs`).
- **Rust migration requirements**: decide keep/drop per quirk; if kept,
  apply at read time identically.
- **Verification status**: VERIFIED.
- **Unresolved questions**: is the mimo rename still needed at this
  commit (model id may be stale) — owner decision.

### SET-04 — Read helpers

- **`getSettings()`** → merged settings (above).
- **`isCloudEnabled()`** → `settings.cloudEnabled === true`.
- **`getCloudUrl()`** → `settings.cloudUrl || CLOUD_URL ||
  NEXT_PUBLIC_CLOUD_URL || ""`.
- **`exportSettings()`** → RAW stored JSON (no defaults merge) — used by
  `exportDb`.
- **Source**: `src/lib/db/repos/settingsRepo.js` 107-145.
- **Trigger**: callers.
- **Inputs**: none.
- **Processing**: DB read + merge (except exportSettings).
- **Outputs**: settings variants.
- **Side effects**: none.
- **Dependencies**: adapter.
- **Error cases**: DB error propagates.
- **Edge cases**: `exportSettings` returns `{}` when row absent.
- **Test evidence**: n/a.
- **OpenProxy comparison**: N/A detail.
- **Rust migration requirements**: keep raw-vs-merged distinction
  (export must not inject defaults).
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### SET-05 — Write path & API-level guards

- **`updateSettings(updates)`**: transaction read-merge-write; returns
  merged-with-defaults. Callers may pass ANY keys (no whitelist at repo
  level).
- **API guard (`PATCH /api/settings`)**: strips `password` and
  `mitmSudoEncrypted` BEFORE merge (mass-assignment block, CWE-915);
  password change requires `newPassword` + `currentPassword` verified
  against stored bcrypt hash (or absent/`"123456"` when no hash);
  bcrypt cost 10; empty `oidcClientSecret` ignored (keeps stored).
- **Side effects after write** (route-level, order):
  `applyOutboundProxyEnv(settings)` when any of
  `outboundProxyEnabled/outboundProxyUrl/outboundNoProxy` present;
  `resetComboRotation()` when any of `comboStrategy/
  comboStickyRoundRobinLimit/comboStrategies` present;
  `configureQuotaAutoPing(settings)` (dynamic import, fire-and-forget
  with `.catch` warn) when `claudeAutoPing`/`codexAutoPing` present.
- **Source**: `settingsRepo.js` 113-126;
  `src/app/api/settings/route.js` 38-113.
- **Trigger**: PATCH requests, internal callers (overrides route writes
  `providerOverrides`, reset-password writes `password:null`, OAuth
  flows may write tokens-in-settings? — check).
- **Inputs**: partial settings.
- **Processing**: merge + conditional side effects.
- **Outputs**: merged settings (route strips secrets again).
- **Side effects**: env vars, in-memory rotation/auto-ping state, DB.
- **Dependencies**: bcryptjs, outboundProxy, combo service, quotaAutoPing.
- **Error cases**: 400/401 password flow; 500 generic.
- **Edge cases**: PATCH can set `providerOverrides` (used by
  `/api/providers/[id]/overrides`) and arbitrary unknown keys.
- **Test evidence**: settings tests.
- **OpenProxy comparison**: `settings_payload_rules.rs` — verify same
  protected-key list and side-effect triggers.
- **Rust migration requirements**: same strip-list, password-change
  contract, and the three conditional side effects (or documented
  equivalents).
- **Verification status**: VERIFIED.
- **Unresolved questions**: other internal `updateSettings` callers —
  grep needed for complete side-effect inventory (e.g. tunnel enable,
  OIDC config writes); `applyOutboundProxyEnv` internals not read.

### SET-06 — Password & auth-related settings

- **Description**: `settings.password` = bcrypt hash (cost 10) of
  dashboard password; absent → fallback `INITIAL_PASSWORD || "123456"`.
  `authMode` ∈ {password, sso, saml, oidc}-ish (route checks
  `"sso"|"saml"|"oidc"`); `ssoType` ∈ {oidc, saml}; `requireLogin`
  (default true) gates dashboard+API auth; `tunnelDashboardAccess`
  (default true) gates tunnel-host dashboard access.
- **Source**: `settingsRepo.js` defaults; `src/app/api/auth/login/
  route.js` (read); `src/lib/auth/dashboardSession.js`
  `verifyDashboardPassword` 77-84.
- **Trigger**: login, guard checks.
- **Inputs**: password strings.
- **Processing**: bcrypt compare; env fallback.
- **Outputs**: auth decisions.
- **Side effects**: none (reads).
- **Dependencies**: bcryptjs.
- **Error cases**: n/a.
- **Edge cases**: `verifyDashboardPassword` uses same fallback —
  DB export/import re-auth accepts `"123456"` on fresh installs.
- **Test evidence**: auth tests.
- **OpenProxy comparison**: OpenProxy auth (`src/server/auth`) — verify
  password storage format compat (bcrypt hash portable).
- **Rust migration requirements**: bcrypt verify compatible with
  bcryptjs output (standard bcrypt — fine); same fallback chain.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### SET-07 — Cloud sync settings

- **Description**: `cloudEnabled`, `cloudUrl` (not in defaults — read
  via `getCloudUrl()` fallback chain), `isCloudEnabled()`. The actual
  cloud sync implementation (`/api/cloud`, worker `cloud/` dir) is NOT
  in this repo per project docs — settings keys exist but sync logic is
  external/absent.
- **Source**: `settingsRepo.js` 8, 128-141; route inventory.
- **Trigger**: cloud features.
- **Inputs**: settings.
- **Processing**: flag reads.
- **Outputs**: bool/url.
- **Side effects**: none in this repo.
- **Dependencies**: external cloud service.
- **Error cases**: n/a.
- **Edge cases**: `cloudUrl` absent from DEFAULT_SETTINGS → `undefined`
  until set; `getCloudUrl` falls back to env.
- **Test evidence**: none found.
- **OpenProxy comparison**: OpenProxy has `cloud_sync.rs`,
  `cloud_credentials.rs` — likely a DIFFERENT cloud backend
  (INTENTIONAL_CHANGE candidate; verify which cloud 9router targets —
  `CLOUD_URL`/`NEXT_PUBLIC_CLOUD_URL` envs).
- **Rust migration requirements**: decide whether to implement 9router
  cloud sync contract or keep OpenProxy's — owner decision needed.
- **Verification status**: PARTIAL (settings side verified; sync
  protocol UNKNOWN — cloud code absent from repo).
- **Unresolved questions**: where cloud sync client lives (maybe
  `open-sse` or absent); protocol contract unknown → UNKNOWN.

### SET-08 — Observability-related settings

- **Description**: `enableObservability` (UI flag), `observabilityMax
  Records` (1000), `observabilityBatchSize` (20),
  `observabilityFlushIntervalMs` (5000), `observabilityMaxJsonSize` (5 —
  multiplied by 1024 at use site → bytes). Env overrides:
  `ENABLE_REQUEST_LOGS` (presence short-circuits: `"true"`→enabled else
  disabled, ignoring UI flag), `OBSERVABILITY_ENABLED`,
  `OBSERVABILITY_MAX_RECORDS`, `OBSERVABILITY_BATCH_SIZE`,
  `OBSERVABILITY_FLUSH_INTERVAL_MS`, `OBSERVABILITY_MAX_JSON_SIZE`.
  Config cached 5 s. Full write path: spec 05 DB-DATA-13.
- **Source**: `src/lib/db/repos/requestDetailsRepo.js` 13-55;
  defaults `settingsRepo.js` 42-46.
- **Trigger**: `saveRequestDetail`, settings reads.
- **Inputs**: settings + env.
- **Processing**: precedence — `ENABLE_REQUEST_LOGS` defined → use it
  (env wins entirely); else `enableObservability` boolean if present →
  UI flag; else `OBSERVABILITY_ENABLED !== "false"` env fallback
  (default enabled!). Sizing: settings value OR env OR default, per
  field.
- **Outputs**: `{enabled, maxRecords, batchSize, flushIntervalMs,
  maxJsonSize(bytes)}`.
- **Side effects**: none.
- **Dependencies**: settingsRepo, env.
- **Error cases**: settings read failure → all-disabled defaults
  (catch branch 44-52).
- **Edge cases**: default-enabled when nothing configured
  (`envFallback = OBSERVABILITY_ENABLED !== "false"` → true) BUT
  `enableObservability` default in settings is `false` and it IS a
  boolean → uiFlag path wins → effectively disabled by default via
  settings. Only when settings lack the key does env fallback apply.
- **Test evidence**: requestDetails tests.
- **OpenProxy comparison**: `src/server/api/observability.rs`,
  `request_logger.rs`.
- **Rust migration requirements**: identical precedence chain — easy to
  get wrong; document explicitly.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### SET-09 — Proxy & networking settings

- **Description**: Global outbound proxy: `outboundProxyEnabled`,
  `outboundProxyUrl`, `outboundNoProxy` → applied live via
  `applyOutboundProxyEnv(settings)` on PATCH (env mutation, no restart).
  Per-connection proxy: `connectionProxyEnabled/Url/NoProxy` inside
  `providerSpecificData` (NOT settings). Per-provider header overrides:
  `providerOverrides` map (see DASH-06 overrides route).
  `mitmRouterBaseUrl` default `http://localhost:20128`.
- **Source**: `settingsRepo.js` 47-50, 68-69; `settings/route.js`
  81-88; `src/lib/network/outboundProxy.js` (not read — PARTIAL);
  `src/lib/network/connectionProxy.js` (referenced).
- **Trigger**: settings PATCH; request dispatch reads.
- **Inputs**: settings fields.
- **Processing**: env apply; per-request resolution.
- **Outputs**: env vars / per-request proxy config.
- **Side effects**: process env mutation.
- **Dependencies**: outboundProxy module.
- **Error cases**: n/a at settings layer.
- **Edge cases**: merge quirk SET-03.1 auto-enables flag when URL set.
- **Test evidence**: proxy-related tests.
- **OpenProxy comparison**: OpenProxy proxy handling — verify env vs
  config approach.
- **Rust migration requirements**: same keys; env-apply side effect or
  documented equivalent (Rust likely keeps config in state, not env —
  flag as likely INTENTIONAL_CHANGE).
- **Verification status**: PARTIAL (settings side verified;
  outboundProxy/connectionProxy internals not read).
- **Unresolved questions**: `applyOutboundProxyEnv` exact env vars set;
  whether env mutation vs in-memory config matters for parity.

### SET-10 — Feature-flag settings (rtk/caveman/ponytail/headroom/pxpipe/customPrompt/dnsToolEnabled/quotaVisibility/providerStrategies/comboStrategies/stickyRoundRobinLimit/capacityAdapter)

- **Description**: Grouped feature toggles consumed by engine modules:
  - `rtkEnabled` (default true) — RTK token-saver.
  - `cavemanEnabled/Level`, `ponytailEnabled/Level` — prompt savers.
  - `customPromptEnabled/Prompt` — user system prompt.
  - `headroom*` — headroom compression service URL/timeout.
  - `pxpipe*` — pxpipe compression.
  - `dnsToolEnabled` — per-tool DNS overrides map.
  - `quotaVisibility` — per-provider quota display config.
  - `providerStrategies`, `comboStrategies`, `comboStrategy`,
    `comboStickyRoundRobinLimit`, `stickyRoundRobinLimit` — routing
    strategies (combo rotation reset hooked on PATCH).
  - `capacityAdapter` — per-modality model adapter config with the
    mimo-rename read quirk.
  - `claudeAutoPing`, `codexAutoPing` — quota auto-ping opt-ins (not in
    defaults).
- **Source**: `settingsRepo.js` 14-25, 52-70; consumers across
  `open-sse/` and `src/sse/` (not exhaustively traced).
- **Trigger**: engine reads `getSettings()` per request (cached? —
  `getSettings` hits SQLite each call; engine may cache elsewhere —
  UNKNOWN).
- **Inputs**: settings.
- **Processing**: per-module interpretation.
- **Outputs**: feature behavior.
- **Side effects**: PATCH side effects (SET-05).
- **Dependencies**: respective modules.
- **Error cases**: per module.
- **Edge cases**: shallow-merge replacement of nested maps.
- **Test evidence**: per-module tests.
- **OpenProxy comparison**: OpenProxy has equivalent features
  (rtkcaveman etc. per its CLI); verify key names match.
- **Rust migration requirements**: identical key names/defaults;
  consumers are other spec areas.
- **Verification status**: PARTIAL (keys+defaults verified; consumer
  semantics belong to 04-core-engine specs).
- **Unresolved questions**: whether `getSettings` is called per-request
  (perf) or cached — grep `getSettings` call sites if needed.

### SET-11 — Settings in export/import & migration

- **Description**: `exportDb` uses `exportSettings()` = RAW JSON (no
  defaults). `importDb` writes `payload.settings` verbatim into the row
  (no merge with defaults — a partial settings export would LOSE keys
  not present... actually export always contains full raw doc; a
  hand-crafted partial import replaces the whole doc → missing keys fall
  back to defaults on next read). Legacy JSON import
  (`migrate.js` `importLegacyMain` 115-117) writes `data.settings`
  verbatim too.
- **Source**: `src/lib/db/index.js` 75-78, 114-117;
  `src/lib/db/migrate.js` 115-117.
- **Trigger**: DB export/import, legacy migration.
- **Inputs**: settings object.
- **Processing**: verbatim upsert `ON CONFLICT(id) DO UPDATE`.
- **Outputs**: settings row.
- **Side effects**: full replace (not merge) on import.
- **Dependencies**: adapter.
- **Error cases**: none (JSON.stringify of any object).
- **Edge cases**: import does NOT validate settings shape.
- **Test evidence**: migration tests.
- **OpenProxy comparison**: `src/db/sqlite/import.rs`/`export.rs`.
- **Rust migration requirements**: verbatim replace semantics; raw (no
  defaults) on export.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.
