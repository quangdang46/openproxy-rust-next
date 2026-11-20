# Dashboard & Management API

HTTP API surface under `/api/*` used by the dashboard UI, CLI, and tunnel
clients. Reference: 9Router @ `1855aa4`.

Conventions observed across routes: `export const dynamic =
"force-dynamic"` on most routes; errors → `{error: message}` JSON with
500 (or 400/401/403/404/409 as noted); success payloads are unversioned
JSON objects. Route files are Next.js App Router `route.js`.

---

### DASH-01 — Edge guard (`dashboardGuard.js` + `src/proxy.js`)

- **Description**: All authz for dashboard APIs is enforced OUTSIDE route
  handlers, in the Next.js proxy/middleware layer (`src/proxy.js` imports
  `proxy as dashboardProxy` from `./dashboardGuard`; matcher covers the
  app). Decision order in `proxy(request)`:
  1. `LOCAL_ONLY_PATHS` prefix match → require `canAccessLocalOnlyRoute`:
     valid CLI token (`x-9r-cli-token` == `getConsistentMachineId(
     '9r-cli-auth')`), OR (`isLocalRequest` AND `isAuthenticated`). Else
     403 `{"error":"Local only: CLI token required"}`.
  2. `ALWAYS_PROTECTED` prefixes → valid CLI token OR valid JWT
     (`auth_token` cookie → `verifyDashboardAuthToken`), else 401
     `{"error":"Unauthorized"}`. NOTE: `requireLogin=false` does NOT
     bypass this list.
  3. `isPublicLlmApi` (`/v1`, `/v1beta`, `/api/v1`, `/api/v1beta`,
     `/codex`, `/responses` prefixes) → `canAccessPublicLlmApi`: local
     request OR CLI token OR valid API key (Bearer / `x-api-key` /
     `x-goog-api-key` / `?key=` → `validateApiKey`), else 401 `API key
     required for remote API access`.
  4. Any other `/api/*` → public allow-list bypass (`PUBLIC_API_PATHS` +
     public LLM prefixes), else CLI token OR `isAuthenticated`
     (JWT valid OR `settings.requireLogin === false`), else 401.
  5. `/dashboard*` pages → `requireLogin`/`tunnelDashboardAccess` settings;
     tunnel host block → redirect `/login`; no/invalid JWT → redirect
     `/login`; `requireLogin=false` → allow.
  6. `/` → redirect `/dashboard`.
- **Source**: `src/dashboardGuard.js` whole file (288 lines):
  constants 7-14, 22-38, 41-51, 54-72, 75-94; helpers 96-209;
  `proxy` 211-288. `src/proxy.js` lines 1-25 (imports + session-cookie
  redirect branch).
- **Trigger**: every HTTP request.
- **Inputs**: request headers (cookies, `x-9r-cli-token`, auth headers,
  host/origin), `nextUrl.pathname`.
- **Processing**: see decision order.
- **Outputs**: `NextResponse.next()` or JSON error / redirect.
- **Side effects**: DB read of settings per request (`loadSettings`,
  cached? — reads `getSettings()` each call; SQLite read per request —
  note perf); CLI token cached in module var.
- **Dependencies**: `localDb` (settings + `validateApiKey`),
  `dashboardSession`, `trustedPeer`, `machineId`.
- **Error cases**: settings read failure → `loadSettings` returns null →
  `isAuthenticated` falls to JWT-only (fail closed for API; for
  `/dashboard` defaults requireLogin=true).
- **Edge cases**: `isLocalRequest` trusts `x-9r-real-ip` only with
  `hasTrustedPeerHeaders` (stamped by custom-server.js); dev mode falls
  back to loopback `Host` check; `x-9r-via-proxy` header forces non-local;
  Origin must be loopback when present. `PUBLIC_API_PATHS` includes
  `/api/auth/*` subset, `/api/settings/require-login`, `/api/health`,
  `/api/init`, `/api/locale`, `/api/version`.
- **Test evidence**: `tests/unit/auth-status.test.js`, guard `__test__`
  exports (lines 203-209) suggest unit tests exist.
- **OpenProxy comparison**: OpenProxy `src/server/auth` +
  `src/server/api/guard.rs` — verify the same allow/deny lists and the
  ALWAYS_PROTECTED/LOCAL_ONLY distinctions are ported.
- **Rust migration requirements**: middleware-equivalent gate in axum
  (`middleware::from_fn`); preserve exact path lists, header names, and
  status codes; keep CLI-token and JWT paths independent of
  `requireLogin`.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact `src/proxy.js` matcher config (which
  paths invoke the guard) — read lines beyond 25 if needed; Next.js
  `proxy` convention implies matcher in config — PARTIAL on matcher
  coverage.

### DASH-02 — Public & gated endpoint inventory

- **Public (`PUBLIC_API_PATHS`)**: `/api/health`, `/api/init`,
  `/api/locale`, `/api/auth/login`, `/api/auth/logout`,
  `/api/auth/status`, `/api/auth/oidc`, `/api/auth/saml`,
  `/api/version`, `/api/settings/require-login`.
- **Always JWT/CLI-token (`ALWAYS_PROTECTED`)**: `/api/shutdown`,
  `/api/settings/database`, `/api/version/shutdown`,
  `/api/version/update`, `/api/oauth/{cursor,kiro,zed}/auto-import`,
  `/api/oauth/minimax-code(-global)/lease`.
- **Local-only (`LOCAL_ONLY_PATHS`)**: cli-tools cowork/antigravity-mitm,
  `/api/mcp/`, tunnel install/enable/disable/check, oauth auto-imports,
  `/api/auth/reset-password`, headroom start/stop/proxy.
- **Auth-required prefixes (`PROTECTED_API_PATHS`)**: `/api/settings`,
  `/api/keys`, `/api/providers`, `/api/provider-nodes`, `/api/proxy-pools`,
  `/api/combos`, `/api/models`, `/api/usage`, `/api/oauth`, `/api/cloud`,
  `/api/media-providers`, `/api/pricing`, `/api/tags`, `/api/cli-tools`,
  `/api/mcp`, `/api/translator`, `/api/tunnel` — plus deny-by-default for
  any other `/api/*`.
- **Source**: `src/dashboardGuard.js` lines 22-94, 233-239.
- **Trigger**: routing.
- **Inputs**: path.
- **Processing**: prefix matching.
- **Outputs**: allow/deny.
- **Side effects**: none.
- **Dependencies**: none.
- **Error cases**: none.
- **Edge cases**: prefix match (not segment match) — e.g.
  `/api/settingsX` would match `/api/settings`; `/api/mcp/` in
  LOCAL_ONLY has trailing slash so `/api/mcp` bare is not local-only but
  still auth-required.
- **Test evidence**: guard `__test__`.
- **OpenProxy comparison**: `src/server/api/guard.rs`, route table in
  `src/server/api/mod.rs`.
- **Rust migration requirements**: replicate lists exactly; add tests for
  boundary paths.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### DASH-03 — Auth endpoints (`/api/auth/*`)

- **`POST /api/auth/login`**: body `{password}`. IP lockout via
  `loginLimiter` (in-memory; 5 fails → progressive lock 30 s/2 m/10 m/30 m,
  1 h fail window; client IP from `x-9r-real-ip` only when trusted-peer
  headers present, else `x-forwarded-for` when `TRUST_PROXY=true`, else
  `"unknown"` single bucket). Tunnel request + `tunnelDashboardAccess!==
  true` → 403. `authMode` sso/saml/oidc with configured provider → 403
  (password login disabled). Password check: bcrypt vs
  `settings.password`; if no stored hash → compare to
  `INITIAL_PASSWORD || "123456"`. Success → `recordSuccess`, set
  `auth_token` cookie (JWT HS256, 24 h, httpOnly, sameSite=lax, secure
  when `AUTH_COOKIE_SECURE=true` or `x-forwarded-proto: https`).
  **Default-password remote rule**: no stored hash AND no
  `INITIAL_PASSWORD` AND non-local request → 403 `mustChangePassword`
  WITHOUT issuing token (CVE-2026-56679 mitigation, comment lines
  ~60-90). Failure → 401 with `remainingBeforeLock`, or 429 +
  `Retry-After` when locked.
- **`POST /api/auth/logout`**: clears `auth_token`, `oidc_state`,
  `oidc_nonce`, `oidc_code_verifier` cookies; `{success:true}` +
  `Cache-Control: no-store`.
- **`GET /api/auth/status`**: public; returns `{requireLogin, authMode,
  ssoType, oidcConfigured, oidcLoginLabel, samlConfigured,
  samlLoginLabel, hasPassword, displayName, loginMethod, authenticated,
  oidcName/Email/Login, samlName/Email/Login}` from settings + JWT
  session claims; catch-all returns safe defaults with
  `authenticated:false`.
- **`POST /api/auth/reset-password`**: LOCAL_ONLY; `updateSettings({
  password: null })` → reverts to env/default password; never returns
  the literal.
- **OIDC/SAML** (`/api/auth/oidc/{start,callback,test}`,
  `/api/auth/saml/{start,acs,metadata,test}`): standard flows setting
  `auth_token` with provider claims; internals in `src/lib/auth/oidc.js`,
  `saml.js` — PARTIAL (not deep-read).
- **Source**: `src/app/api/auth/login/route.js`, `logout/route.js`,
  `status/route.js`, `reset-password/route.js` (all read);
  `src/lib/auth/loginLimiter.js`, `dashboardSession.js` (read);
  `src/lib/auth/oidc.js`, `saml.js` (exist, not read).
- **Trigger**: login UI, session checks.
- **Inputs**: password, cookies, headers.
- **Processing**: see per-endpoint.
- **Outputs**: cookie + JSON.
- **Side effects**: settings write (reset-password); limiter map.
- **Dependencies**: bcryptjs, jose (JWT), settingsRepo.
- **Error cases**: 400/401/403/429 as above; 500 `{error}`.
- **Edge cases**: JWT secret file auto-generation (see
  state-management DB-STATE-09); `mustChangePassword` has NO remote
  self-service path (deliberate, comment in login route).
- **Test evidence**: `tests/unit/auth-status.test.js`.
- **OpenProxy comparison**: `src/server/auth/*` — OpenProxy uses bcrypt +
  session; verify cookie name/flags and lockout parity or document
  INTENTIONAL_CHANGE.
- **Rust migration requirements**: identical cookie contract
  (`auth_token`, flags), JWT HS256 24 h, lockout schedule, default-
  password remote block.
- **Verification status**: VERIFIED for password/login/status/logout/
  reset; PARTIAL for OIDC/SAML details.
- **Unresolved questions**: OIDC/SAML claim→session mapping details;
  whether OpenProxy supports SSO at all.

### DASH-04 — `GET/PATCH /api/settings` + `GET /api/settings/require-login`

- **`GET /api/settings`**: returns merged settings MINUS `password` and
  `oidcClientSecret`; adds `oidcConfigured` (bool: issuer+clientId+
  secret present), `enableRequestLogs` (`ENABLE_REQUEST_LOGS==="true"`),
  `enableTranslator` (`ENABLE_TRANSLATOR==="true"`), `hasPassword`;
  headers `Cache-Control: no-store` + `revalidate:0`.
- **`PATCH /api/settings`**: body merged via `updateSettings`. Guards:
  strips `password` and `mitmSudoEncrypted` from body (CWE-915 mass-
  assignment block). Password change flow: `newPassword` present →
  requires `currentPassword` when a hash exists (bcrypt compare → 401
  `Invalid current password`); when NO hash exists, `currentPassword`
  must be absent/empty/`"123456"`; then bcrypt(10) hash stored as
  `password`; `newPassword`/`currentPassword` deleted. Empty
  `oidcClientSecret` → field deleted (keep old). Post-write side effects:
  outbound-proxy keys → `applyOutboundProxyEnv(settings)`; combo strategy
  keys → `resetComboRotation()`; `claudeAutoPing`/`codexAutoPing` →
  dynamic import `configureQuotaAutoPing(settings)`. Response = merged
  settings minus secrets + `oidcConfigured`.
- **`GET /api/settings/require-login`**: PUBLIC; `{requireLogin:
  settings.requireLogin !== false, tunnelDashboardAccess:
  settings.tunnelDashboardAccess !== false, tunnelUrl, tailscaleUrl}`;
  on error → `{requireLogin:true}` 200.
- **`GET/POST /api/settings/database`**: ALWAYS_PROTECTED + re-auth:
  CLI-token header bypasses password; else `x-9r-password` header (GET)
  or `password` in JSON body (POST) verified via
  `verifyDashboardPassword` (bcrypt vs stored hash, else
  `INITIAL_PASSWORD||"123456"`). GET → `exportDb()` payload; POST →
  strips `password` from body, `importDb(payload)`, re-applies outbound
  proxy env; errors → 400 with message.
- **Source**: `src/app/api/settings/route.js` (118 lines),
  `require-login/route.js`, `database/route.js`,
  `settings/proxy-test/route.js` (exists, not read — PARTIAL).
- **Trigger**: dashboard settings page, CLI.
- **Inputs**: JSON bodies, headers.
- **Processing**: see per-endpoint; persistence in `settings` table
  (spec 05).
- **Outputs**: settings JSON / export-import payloads.
- **Side effects**: env mutation (proxy), rotation reset, auto-ping
  reconfigure, DB import wipe+rewrite.
- **Dependencies**: settingsRepo, bcryptjs, outboundProxy, combo service,
  quotaAutoPing, localDb export/import.
- **Error cases**: 400 invalid current password flow, 401 wrong
  password, 500 generic; import → 400 `{error: message}`.
- **Edge cases**: PATCH cannot set `password`/`mitmSudoEncrypted` directly
  (stripped); `oidcClientSecret` empty keeps old value; shallow merge
  semantics (see persistence DB-PERS-06).
- **Test evidence**: settings tests in `tests/unit`.
- **OpenProxy comparison**: `src/server/api/settings_payload_rules.rs` +
  settings route — verify protected-key list and password-change flow.
- **Rust migration requirements**: identical protected keys, bcrypt cost
  10, re-auth requirement on DB export/import, post-update side effects.
- **Verification status**: VERIFIED (route + repo read); PARTIAL for
  `proxy-test` and `applyOutboundProxyEnv` internals.
- **Unresolved questions**: full list of settings keys consumed at
  runtime beyond DEFAULT_SETTINGS (e.g. `claudeAutoPing`, `codexAutoPing`
  not in DEFAULT_SETTINGS — accepted anyway via shallow merge).

### DASH-05 — `/api/keys` — client API key management

- **`GET /api/keys`** → `{keys}` (all, createdAt ASC, includes `access`).
- **`POST /api/keys`** body `{name}` (required → 400) → machineId always
  server-derived (`getConsistentMachineId()`) → `createApiKey` → 201
  `{key, name, id, machineId}` (full key returned once).
- **`GET /api/keys/[id]`** → `{key}` or 404.
- **`PUT /api/keys/[id]`** body `{isActive?, access?}`; 404 if missing;
  `access` validated by `validateKeyAccessInput` → 400 on error; returns
  `{key: updated}`.
- **`DELETE /api/keys/[id]`** → `{message:"Key deleted successfully"}` or
  404.
- **Source**: `src/app/api/keys/route.js`, `[id]/route.js`;
  repo: spec 05 DB-DATA-09; key format: `src/shared/utils/apiKey.js`.
- **Trigger**: Endpoint settings page.
- **Inputs**: name, isActive, access.
- **Processing**: see repo contract.
- **Outputs**: key objects (note: GET returns FULL `key` value to
  dashboard — dashboard-authenticated only).
- **Side effects**: DB writes.
- **Dependencies**: apiKeysRepo, machineId, keyAccess utils.
- **Error cases**: 400 name required / bad access; 404; 500.
- **Edge cases**: key `UNIQUE` constraint → duplicate impossible via
  generate; `updateApiKey` rewrites all mutable columns.
- **Test evidence**: `key-access*.test.js`.
- **OpenProxy comparison**: OpenProxy admin key APIs — different key
  format (HMAC); verify dashboard contract mapping.
- **Rust migration requirements**: same CRUD + access validation;
  decide key format (see DB-DATA-09 unresolved).
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether GET should mask keys (it doesn't —
  authenticated dashboard only; note as security observation).

### DASH-06 — `/api/providers` — connection (account) CRUD

- **`GET /api/providers`** → `{connections}`: all connections mapped
  through `toProviderConnectionResponse` (strips `apiKey`,
  `accessToken`, `refreshToken`, `idToken`; for AWS-credentialForm
  providers also strips `providerSpecificData.sessionToken`) and name
  enrichment for compatible providers (`name || nodeNameMap[provider] ||
  providerSpecificData.nodeName || provider`).
- **`POST /api/providers`**: validates provider against
  `APIKEY_PROVIDERS | FREE_TIER_PROVIDERS | authModes includes 'apikey' |
  WEB_COOKIE_PROVIDERS | isOpenAICompatible | isAnthropicCompatible |
  isCustomEmbedding` → 400 `Invalid provider`. Requires apiKey unless
  provider `ollama-local` or `apiKeyOptionalWith` substitute present →
  400 `{API Key|Cookie value} is required`. `name||displayName||
  AI_PROVIDERS[provider].name` required. `normalizeProxyConfig`:
  `connectionProxyEnabled===true` requires non-empty
  `connectionProxyUrl` → 400. `proxyPoolId` must exist (or
  `"__none__"/empty` → null) → 400 `Proxy pool not found`. Compatible
  providers: node must exist → builds `providerSpecificData` from node
  `{prefix, apiType?, baseUrl, nodeName}`. authType = `"cookie"` for web-
  cookie providers else `"apikey"`. `allowOverwrite` = true when body.id
  present or `allowOverwrite===true||overwrite===true`. Name conflict →
  409 `{error, code:"PROVIDER_NAME_CONFLICT", existingId,
  existingName}`. Success → 201 `{connection}`.
- **`GET /api/providers/[id]`** → `{connection}` sanitized or 404.
- **`PUT /api/providers/[id]`**: merges whitelisted fields
  (`name, priority, globalPriority, defaultModel, isActive, apiKey
  (apikey only), testStatus, lastError, lastErrorAt,
  providerSpecificData`); proxy fields merged into
  providerSpecificData only when any proxy field present; `proxyPoolId`
  tri-state (absent=keep, null/""/"__none__"=delete, else set after
  existence check); AWS `sessionToken:""`→keep, `null`→delete. Priority
  change triggers repo reorder. → `{connection}` or 404.
- **`DELETE /api/providers/[id]`** → `{message}` or 404.
- **Sub-routes** (same auth):
  - `GET /api/providers/[id]/models` — live model discovery; compatible
    providers fetch `{baseUrl}/models` (OpenAI: Bearer; Anthropic:
    x-api-key+anthropic-version+Bearer, strips `/messages` suffix);
    registry providers use per-provider resolvers (codex models URL with
    cliVersion, gemini cloudcode endpoint, kiro/kimchi/qoder/grok-cli/
    cursor/zed/cline/nous/commandcode resolvers…) — large file (565+),
    PARTIAL: exact per-provider branches not all enumerated.
  - `POST /api/providers/[id]/test` and `POST
    /api/providers/test-batch` — live credential test via
    `testSingleConnection`/`testUtils.js` (not read — PARTIAL).
  - `POST /api/providers/[id]/test-models` — per-model test (not read).
  - `GET /api/providers/[id]/overrides` / `PUT` — per-provider header
    overrides stored in `settings.providerOverrides[canonicalProvider]`;
    validation: ≤20 headers, RFC7230 token names, ≤8192-char values, no
    CR/LF, BLOCKED set {host, content-length, content-type, connection,
    transfer-encoding, authorization, cookie}; empty override deletes key;
    GET also returns `builtinHeaders` from registry.
  - `GET /api/providers/validate` — pre-save API-key validation probe
    (web/media/LLM provider-specific probe logic — large, PARTIAL).
  - `GET /api/providers/client` — sanitized connection list for client
    UIs: SAFE_FIELDS/SAFE_PSD_FIELDS whitelists, `maskName` (long token-
    like names → first8+`***`), pagination (`page`,`pageSize` ≤500),
    sorting, usage-eligibility filtering, `backfillCodexEmails` side
    effect.
  - `GET /api/providers/suggested-models`, `GET/POST/DELETE
    /api/providers/web-login`, `GET /api/providers/kilo/free-models` —
    exist; PARTIAL (not read).
- **Source**: `src/app/api/providers/route.js`, `[id]/route.js`,
  `[id]/models/route.js` (GET at 565+), `[id]/overrides/route.js`,
  `[id]/test/route.js`, `client/route.js`, `validate/route.js`;
  sanitization `src/lib/providerConnectionResponse.js`.
- **Trigger**: dashboard providers page, CLI.
- **Inputs**: JSON bodies, query params.
- **Processing**: route validation → repo calls (spec 05).
- **Outputs**: `{connections|connection|node|proxyPool|...}` JSON.
- **Side effects**: DB writes; live upstream fetches (models/test/
  validate); settings writes (overrides); `backfillCodexEmails`.
- **Dependencies**: localDb repos, provider constants, node modules,
  network.
- **Error cases**: 400 validation, 404 missing, 409 name conflict, 500.
- **Edge cases**: `providerSpecificData` merge is shallow — PUT replaces
  listed keys but keeps unlisted existing keys; `apiKey` update only for
  `authType==="apikey"`.
- **Test evidence**: `tests/unit/provider-*.test.js`,
  `compatible-provider-connections.test.js`.
- **OpenProxy comparison**: `src/server/api/providers.rs`,
  `provider_nodes.rs`, `provider_connection_test.rs`,
  `provider_overrides.rs`, `sanitization.rs` — OpenProxy already ports
  much of this; verify field whitelists match.
- **Rust migration requirements**: identical sanitization (never leak
  tokens), conflict error shape, proxy/pool validation, override header
  rules.
- **Verification status**: VERIFIED for CRUD/overrides/client/validate-
  top; PARTIAL for models-discovery branch details, test endpoints,
  web-login, suggested-models.
- **Unresolved questions**: full per-provider model-discovery matrix;
  `testSingleConnection` semantics (writes testStatus/lastError back to
  DB — confirm).

### DASH-07 — `/api/provider-nodes` — compatible provider endpoints

- **`GET`** → `{nodes}`.
- **`POST`** body `{name, prefix, apiType?, baseUrl?, type?}`:
  name+prefix required → 400. `type` default `"openai-compatible"`.
  - openai-compatible: `apiType ∈ {chat, responses}` required; id =
    `{OPENAI_COMPATIBLE_PREFIX}{apiType}-{generateId()}`; default baseUrl
    `https://api.openai.com/v1`.
  - custom-embedding: id `{CUSTOM_EMBEDDING_PREFIX}{id}`; baseUrl
    sanitized (strip trailing `/` and `/embeddings`); default
    `https://api.openai.com/v1`.
  - anthropic-compatible: id `{ANTHROPIC_COMPATIBLE_PREFIX}{id}`;
    baseUrl sanitized (strip `/` and `/messages`); default
    `https://api.anthropic.com/v1`.
  - else 400 `Invalid provider node type`.
  → 201 `{node}`.
- **`PUT /api/provider-nodes/[id]`**: node must exist; name/prefix/
  baseUrl required; apiType validated only for openai-compatible;
  baseUrl re-sanitized per type; then updates ALL connections with
  `provider === id`, rewriting their `providerSpecificData`
  `{prefix, apiType(openai only), baseUrl, nodeName}` (non-atomic —
  `Promise.all` of separate updates).
- **`DELETE /api/provider-nodes/[id]`**: deletes all connections with
  `provider===id` then the node (also non-atomic across the two repo
  calls; node delete itself cascades customModels kv keys).
- **`POST /api/provider-nodes/validate`** exists (not read — PARTIAL).
- **Source**: `src/app/api/provider-nodes/route.js`, `[id]/route.js`;
  prefixes from `src/shared/constants/providers`.
- **Trigger**: dashboard provider nodes UI.
- **Inputs**: node fields.
- **Processing**: see above.
- **Outputs**: `{nodes|node|success}`.
- **Side effects**: cascading connection/custom-model deletes; bulk
  connection updates.
- **Dependencies**: nodesRepo, connectionsRepo, generateId.
- **Error cases**: 400 validation, 404, 500.
- **Edge cases**: id prefix constants — exact prefix strings live in
  `src/shared/constants/providers.js` (not read; mark PARTIAL for exact
  values).
- **Test evidence**: provider-node tests.
- **OpenProxy comparison**: `src/server/api/provider_nodes.rs`.
- **Rust migration requirements**: same id-prefix scheme, sanitization,
  cascade semantics; consider atomicity improvement → flag.
- **Verification status**: VERIFIED (routes); PARTIAL (prefix constant
  values, validate endpoint).
- **Unresolved questions**: exact `OPENAI_COMPATIBLE_PREFIX` etc. values;
  whether PUT's per-connection updates should be one transaction.

### DASH-08 — `/api/proxy-pools` — proxy pool CRUD + test

- **`GET /api/proxy-pools?isActive=&includeUsage=`** → `{proxyPools}`;
  `includeUsage=true` adds `boundConnectionCount` computed by scanning
  all connections' `providerSpecificData.proxyPoolId`.
- **`POST`**: `normalizeProxyPoolInput` — name+proxyUrl required; `type ∈
  {http, vercel, cloudflare, deno, netlify}` else `"http"`; isActive
  default true; strictProxy bool. → 201 `{proxyPool}`.
- **`GET /api/proxy-pools/[id]`** → `{proxyPool}` or 404.
- **`PUT /api/proxy-pools/[id]`**: partial update of
  name/proxyUrl/noProxy/isActive/strictProxy/type (same validation;
  absent fields untouched).
- **`DELETE /api/proxy-pools/[id]`**: 409 `{error:"Proxy pool is
  currently in use", boundConnectionCount}` if any connection references
  it; else delete → `{success:true}`.
- **`POST /api/proxy-pools/[id]/test`** exists (not read — PARTIAL);
  deploy routes (`vercel-deploy`, `deno-deploy`, `netlify-deploy`,
  `cloudflare-deploy`) exist — out of scope/PARTIAL.
- **Source**: `src/app/api/proxy-pools/route.js`, `[id]/route.js`
  (read), `[id]/test/route.js` + deploy routes (exist).
- **Trigger**: dashboard proxy pools page.
- **Inputs**: pool fields, query flags.
- **Processing**: repo calls + usage scan.
- **Outputs**: `{proxyPools|proxyPool|success}`.
- **Side effects**: DB writes.
- **Dependencies**: proxyPoolsRepo, connectionsRepo.
- **Error cases**: 400 validation, 404, 409 in-use.
- **Edge cases**: `isActive` query parsed via `toBoolean` ("true"/"false"
  strings only).
- **Test evidence**: proxy-pool tests.
- **OpenProxy comparison**: `src/server/api/` pool routes (`pool_ext` CLI
  exists; check api/mod.rs merges).
- **Rust migration requirements**: same 409 contract, type whitelist.
- **Verification status**: VERIFIED for CRUD; PARTIAL for test/deploy.
- **Unresolved questions**: test endpoint semantics; deploy flows.

### DASH-09 — `/api/combos` — combo CRUD + presets

- **`GET /api/combos`** → `{combos}` (createdAt ASC).
- **`POST`**: `name` required; regex `/^[a-zA-Z0-9_.\-]+$/` → 400;
  `getComboByName` pre-check → 400 `Combo name already exists`;
  `{name, models||[], kind||null}` → 201 combo object.
- **`GET /api/combos/[id]`** → combo or 404.
- **`PUT /api/combos/[id]`**: name regex + uniqueness (excluding self);
  captures prev name, updates, calls `resetComboRotation(prev.name)` and
  `resetComboRotation(new name if changed)`; 404 if missing.
- **`DELETE /api/combos/[id]`**: delete + `resetComboRotation(prev.name)`;
  `{success:true}` or 404.
- **`GET/POST /api/combos/presets`**: preset catalog (file not read —
  PARTIAL; `src/lib/comboPresets.js` exists).
- **Source**: `src/app/api/combos/route.js`, `[id]/route.js`,
  `presets/route.js` (partial); `open-sse/services/combo.js`
  `resetComboRotation`.
- **Trigger**: dashboard combos page.
- **Inputs**: name/kind/models.
- **Processing**: repo + rotation invalidation.
- **Outputs**: combo JSON.
- **Side effects**: in-memory rotation state reset.
- **Dependencies**: combosRepo, combo service.
- **Error cases**: 400 name/duplicate, 404, 500.
- **Edge cases**: name regex allows `.` and `-`; uniqueness is app-level
  + UNIQUE constraint.
- **Test evidence**: `tests/unit/combo-*.test.js` (extensive).
- **OpenProxy comparison**: OpenProxy combo APIs in `src/server/api/`
  (combo routes exist per AGENTS.md core surfaces).
- **Rust migration requirements**: same name validation, rotation-reset
  hook (or equivalent state invalidation).
- **Verification status**: VERIFIED for CRUD; PARTIAL for presets.
- **Unresolved questions**: preset catalog contents/source.

### DASH-10 — `/api/models*` — model catalog, aliases, custom, disabled, availability, misc

- **`GET /api/models`**: merges `AI_MODELS` constants (filtered by
  disabled map via provider alias) with capability data
  (`getCapabilitiesForModel`) + `fullModel`/`routedModel`/`alias`/`caps`;
  appends custom models (kv `customModels`, type `llm` only) skipping
  shadow duplicates; stored `caps` override heuristics.
- **`PUT /api/models`**: `{model, alias}` required; rejects alias already
  used by a different model → 400 `Alias already in use`;
  `setModelAlias(model, alias)` — writes the OPPOSITE kv direction vs
  `/api/models/alias` (see unresolved — confirmed dual-direction mixed
  map; do not "fix" blindly).
- **`GET /api/models/alias`** → `{aliases}`; **`PUT`** `{model, alias}` →
  `setModelAlias(alias, model)`; **`DELETE ?alias=`** →
  `deleteModelAlias(alias)`.
- **`GET /api/models/custom`** → `{models}`; **`POST`** `{providerAlias,
  id, type?, name?, caps?, transport?}` — caps whitelisted to boolean
  `CAPACITY_META` keys; transport validated via `isSttTransport` only for
  type `stt`; `addCustomModel` returns `{success, added}` (added=false on
  update); **`DELETE ?providerAlias&id&type=`**.
- **`GET /api/models/disabled?providerAlias=`** → `{ids}` or `{disabled}`;
  **`POST`** `{providerAlias, ids[]}` → disableModels; **`DELETE
  ?providerAlias[&id=]`** → enableModels (no id → clear provider).
- **`GET /api/models/availability`** → `{models, unavailableCount}`:
  scans connections for active `modelLock_*` fields (value = future
  timestamp) → `{provider, model, status:"cooldown", until,
  connectionId, connectionName, lastError}`; connections with
  `testStatus==="unavailable"` and no locks → `model:"__all"` entry.
  **`POST`** `{action:"clearCooldown", provider, model}` → sets
  `modelLock_{model}=null` on matching connections (+ resets
  testStatus/lastError/backoffLevel when unavailable).
- **`GET /api/models/catalog-sync`** → sync state + catalog file stats;
  **`POST`** → run `syncModelCatalog()` now (503 if in progress).
- **`POST /api/models/test`** exists (not read — PARTIAL).
- **Source**: files under `src/app/api/models/`; repo:
  `aliasRepo.js`, `disabledModelsRepo.js`; `src/lib/modelCatalog/sync.js`.
- **Trigger**: dashboard models pages.
- **Inputs**: alias/custom/disabled payloads, query params.
- **Processing**: see per-endpoint.
- **Outputs**: JSON.
- **Side effects**: kv/settings writes; connection updates (cooldown
  clear); catalog file sync.
- **Dependencies**: repos, constants, capabilities, modelCatalog.
- **Error cases**: 400 validation, 500.
- **Edge cases**: alias arg-order inconsistency (above); custom model
  update merges only provided fields.
- **Test evidence**: model/provider tests.
- **OpenProxy comparison**: `src/server/api/models_alias.rs`,
  `models_custom.rs`, `models_disabled.rs`, `models_availability.rs`,
  `catalog_sync.rs`, `model_merge.rs` — OpenProxy already split these;
  verify the alias key-direction bug is NOT ported.
- **Rust migration requirements**: pick ONE alias direction and migrate
  existing kv data accordingly — MUST be resolved with owner (see
  unresolved).
- **Verification status**: VERIFIED routes; PARTIAL catalog-sync/test
  internals; alias-direction flagged.
- **Unresolved questions**: **CONFIRMED dual-direction write into one
  kv scope.** Repo `setModelAlias(alias, model)` → `aliasKv.set(alias,
  model)` i.e. kv key=first arg, value=second (`aliasRepo.js` 14-16,
  `kvStore.js` 18-21). Routing consumers
  (`open-sse/services/model.js` `resolveModelAliasFromMap` lines 61-90,
  doc "Format: { alias: 'provider/model' }") expect key=alias-name →
  value=`provider/model` — the direction written by
  `/api/models/alias` PUT (`setModelAlias(alias, model)`).
  `/api/models` PUT instead calls `setModelAlias(model, alias)` →
  key=`provider/model` → value=alias-name; `GET /api/models` reads
  `modelAliases[fullModel]` expecting exactly that direction for display
  (`route.js` 29, 66). So BOTH directions coexist in scope
  `modelAliases`: routing-relevant entries (alias→provider/model) and
  display-only entries (provider/model→alias) which routing ignores
  (value lacks `/` and isn't an object → `resolveModelAliasFromMap`
  returns null, lines 69-84). `/api/models/alias` DELETE removes by
  key=alias only. Whether the display-direction entries cause any
  routing mis-resolution (e.g. an alias literally named `provider/model`)
  is an edge to test; whether this dual-use is intentional or a bug
  needs owner decision — flag as MISMATCH candidate for migration:
  Rust should either split scopes (`modelAliases` vs display aliases) or
  replicate the mixed map exactly.

### DASH-11 — `/api/usage*` — usage stats, history, logs, details, per-connection

- **`GET /api/usage/stats?period=`**: period ∈ {today,24h,7d,30d,60d,all}
  default `7d` → `getUsageStats(period)` (spec 05 DB-DATA-12).
- **`GET /api/usage/history`** → `getUsageStats()` default args.
- **`GET /api/usage/chart?period=`**: same period validation →
  `getChartData`.
- **`GET /api/usage/logs`** and **`GET /api/usage/request-logs`**: both →
  `getRecentLogs(200)` formatted text lines (duplicate endpoints).
- **`GET /api/usage/request-details?page=&pageSize=&provider=&model=&
  connectionId=&status=&startDate=&endDate=`**: page≥1, pageSize 1-100
  (default 20) → `getRequestDetails`; response details REDACTED —
  `request/providerRequest/providerResponse/response` replaced with
  `{redacted:true}` (privacy fix, comment in route).
- **`GET /api/usage/providers`** → `{providers:[{id,name}]}`: DISTINCT
  provider column from requestDetails + node/registry display names.
- **`GET /api/usage/stream`**: SSE (spec 05 DB-STATE-03).
- **`GET /api/usage/[connectionId]`**: connection must exist (404);
  authType oauth OR (apikey/api_key AND provider ∈
  USAGE_APIKEY_PROVIDERS) OR lease connection → else `{message:"Usage
  not available for this connection"}`; resolves proxy config with
  `strictProxy:false`; OAuth → `refreshAndUpdateCredentials` (re-reads
  latest row first — refresh-token rotation race fix; unrecoverable
  refresh error → throw 401 path); `getUsageForProvider(connection,
  proxyOptions, {force})`; auth-expired message → force refresh + retry
  once; returns provider usage JSON.
- **`POST /api/usage/[connectionId]/claude-reset`** and
  **`GET|POST /api/usage/[connectionId]/codex-reset-credits`**: exist;
  PARTIAL (not read).
- **Source**: `src/app/api/usage/**` files read; repo spec 05.
- **Trigger**: dashboard usage/quota pages.
- **Inputs**: query params, connectionId.
- **Processing**: repo aggregations + live provider usage fetch.
- **Outputs**: stats JSON / SSE / text logs / redacted details.
- **Side effects**: token refresh writes connection row; proxy use.
- **Dependencies**: usageDb repos, tokenRefresh, executors, usage
  service, connectionProxy.
- **Error cases**: 400 bad period/pageSize, 404 connection, 401 refresh
  failure, 500.
- **Edge cases**: `?force=1` bypasses usage cache; duplicate logs
  endpoints.
- **Test evidence**: `tests/unit/usage-*.test.js`,
  `usage-route-lease.test.js`.
- **OpenProxy comparison**: `src/server/api/usage.rs`,
  `quota_auto_ping.rs`, `quota_ping_schedule.rs`.
- **Rust migration requirements**: identical period set, redaction
  contract, SSE framing, per-connection eligibility rules.
- **Verification status**: VERIFIED for stats/history/chart/logs/
  request-details/providers/stream/[connectionId]-GET-top; PARTIAL for
  claude-reset/codex-reset-credits and deep usage-service behavior.
- **Unresolved questions**: `getUsageForProvider` provider matrix;
  reset-credits flows.

### DASH-12 — Misc management endpoints

- **`GET /api/health`** → `{ok:true}` + `Access-Control-Allow-*: *`
  (public).
- **`GET /api/init`** → `"Initialized"` 200 text (public; Next.js init
  hook).
- **`GET /api/locale`** → locale payload (public; not read — PARTIAL).
- **`GET /api/version`** → `{currentVersion, latestVersion, hasUpdate}`;
  npm registry fetch `9router/latest` with 4 s timeout, 1 h global cache
  (`global.__npmVersionCache`), semver-ish compare; public.
- **`POST /api/version/update`**, **`POST /api/version/shutdown`**:
  ALWAYS_PROTECTED; update not read (PARTIAL); shutdown →
  `killAppProcesses()` best-effort then `process.exit(0)` after 500 ms.
- **`POST /api/shutdown`**: requires `NODE_ENV!=="production"` AND
  `Authorization: Bearer $SHUTDOWN_SECRET` → 401 otherwise; exits after
  500 ms.
- **`GET /api/tags`**: CORS `*`; returns `ollamaModels` static list.
- **`GET /api/pricing`** → merged pricing (user+defaults); **`PATCH`**
  validates `{provider:{model:{input,output,cached,reasoning,
  cache_creation}}}` — only those 5 numeric ≥0 fields allowed →
  `updatePricing`; **`DELETE ?provider=&model=`** → resetPricing(
  provider[,model]) or resetAllPricing; returns merged pricing after
  mutation.
- **`GET/POST /api/translator/{load,save}`**, console-logs(+stream),
  send, translate — translator playground; auth-gated; PARTIAL.
- **`/api/oauth/**`, `/api/cloud`, `/api/media-providers/**`,
  `/api/cli-tools/**`, `/api/mcp/**`, `/api/tunnel/**`, `/api/headroom/**`,
  `/api/pxpipe/**`** — inventoried; internals belong to other spec areas.
- **Source**: files named; `src/app/api/**`.
- **Trigger**: dashboard/misc clients.
- **Inputs/Outputs**: per endpoint.
- **Side effects**: process exit (shutdowns), npm fetch, settings/DB
  writes (pricing), file reads.
- **Dependencies**: per endpoint.
- **Error cases**: per endpoint.
- **Edge cases**: `/api/shutdown` double-gated (env + secret); version
  cache survives hot reload via global.
- **Test evidence**: scattered unit tests.
- **OpenProxy comparison**: `src/server/api/{pricing,tags,shutdown,
  version…}.rs` equivalents — verify route parity list.
- **Rust migration requirements**: same auth classification per route;
  pricing field whitelist; shutdown safeguards.
- **Verification status**: PARTIAL (inventory complete; several
  endpoint internals unread).
- **Unresolved questions**: per-endpoint details for oauth/cloud/
  media-providers/cli-tools/mcp/tunnel/headroom/pxpipe/translator —
  assign to their spec areas.
