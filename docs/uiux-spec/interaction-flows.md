# Interaction Flows

Key user flows as they exist in each codebase. Both sides implement the same
flows (OpenProxy is a port); differences and gaps are flagged.

## 1. Dashboard login (password + SSO)

**9router** — `src/app/login/page.js` (271 lines):
1. `GET /api/auth/status` on mount (5s abort timeout) → returns
   `authenticated`, `requireLogin`, `hasPassword`, `authMode`
   (`password|oidc|saml|sso|both`), `ssoType`, `oidcConfigured`,
   `oidcLoginLabel`, `samlConfigured`, `samlLoginLabel`.
2. Authenticated or `requireLogin === false` → redirect `/dashboard`.
3. Password mode: `POST /api/auth/login`; rate-limit countdown from
   `retryAfter`; `mustChangePassword` → forced new-password form.
4. SSO mode: buttons dispatch `window.location.href =
   "/api/auth/oidc/start"` or `"/api/auth/saml/start"`.

**OpenProxy** — `web/src/pages/login.astro` +
`web/src/components/LoginPageClient.tsx` (480 lines): identical state
machine and `/api/auth/status` contract (`LoginPageClient.tsx:95-160`),
plus OIDC callback error surfacing from query params (`:131-140`). Backend:
Rust `src/server/api/auth.rs` + `src/server/auth/{oidc,saml}.rs`; routes
`/api/auth/{login,logout,status,password,oidc/{login,start,callback,test},
saml/{start,acs,metadata,test},sessions,session/{id}}`.
**Parity: YES.**

## 2. Provider OAuth connect

**9router**:
- Entry points: `providers/new` wizard (authMethod `oauth2` → "Connect with
  OAuth2"), provider detail page, `AddApiKeyModal` OAuth tab.
- `OAuthModal.js` (shared component): provider-specific flows — device-code
  providers (`deviceCodeProviders` list incl. codebuddy-intl, github, glm,
  grok-cli, nous) call `requestDeviceCode` then poll `pollToken`; Kiro IDC
  device flow via `idcConfig`; generic authorize → popup/redirect.
- Redirect lands on `/callback` (`src/app/callback/page.js`): relays
  `{code, token, state, error}` via `postMessage` to opener (allowlisted
  origins: same-origin + `http://localhost:1455` for Codex),
  `BroadcastChannel("oauth_callback")`, `localStorage` fallback.
- Provider-specific routes: `/api/oauth/{codex,cursor,commandcode,gitlab,
grok-cli,iflow,kiro,xiaomi-mimo,zed}/*` plus generic
  `/api/oauth/[provider]/[action]`.

**OpenProxy**:
- Same entry points (richer `ProvidersNewPageClient` with OAuth group;
  `startOAuth` does `window.location.href = /api/oauth/{id}/start` —
  `ProvidersNewPageClient.tsx:164-165`).
- `OAuthModal.tsx` ported incl. device-code polling
  (`/api/oauth/{provider}/device-code` + `/poll`, `:194-224`) and Kiro IDC.
- `pages/callback.astro` + `components/page.tsx` `CallbackContent` — same
  3-channel relay with origin allowlist.
- Dedicated modals ported: `CursorAuthModal`, `GitLabAuthModal`,
  `IFlowCookieModal`, `KiroAuthModal`/`KiroOAuthWrapper`/
  `KiroSocialOAuthModal`, `XiaomiMimoAuthModal`, `ZedAuthModal`.
- Rust generic routes `/api/oauth/{provider}/{authorize,callback,
device_code,device-code,exchange,poll,poll-status,refresh,start,
start-proxy,stop-proxy,status,register-session,lease-connect,lease-status}`
  + specific codex/cursor/gitlab/grok-cli/iflow/kiro/xiaomi-mimo/zed routes.
**Parity: YES**, except CommandCode auto-import (G3) — 9router can import
the Command Code CLI session; OpenProxy cannot.

## 3. Add / switch provider account (connection)

**9router** — `/dashboard/providers/[id]`:
- `ConnectionsCard` lists connections (`ConnectionRow`): status badges,
  `CooldownTimer`, error tags, per-connection test, delete, set-active.
- Add paths: `AddApiKeyModal` (single + bulk paste, provider-specific data:
  Azure endpoint/deployment, Cloudflare accountId, Bedrock profile/region/
  keys, Ollama baseUrl, regions; inline validation via
  `/api/providers/validate`), OAuth via `OAuthModal`, **WebLoginButton**
  for web providers, `MinimaxLeaseButton` for minimax-code (desktop-app
  lease → `/api/oauth/minimax-code/lease`), kiro social auth.
- Account fallback/switching itself is backend (`src/sse` account-selection
  loop); UI only manages credentials.

**OpenProxy** — `ProviderDetailPageClient.tsx` (2201 lines) +
`components/providers/*`: same connection list/test/cooldown/lease/bulk
import/suggested-models/auto-ping. `AddApiKeyModal.tsx` (552 lines) ported
with same provider-specific data sections.
**Parity: YES except WebLoginButton (G1) and CommandCode auto-import (G3).**

## 4. Provider configuration

**Both**: `/dashboard/providers/new` wizard → create provider/connection;
`/dashboard/providers/[id]` manages available models (enable/disable/custom
via `ModelsCard`/`ModelRow`/`ModelAvailabilityBadge`), compatible models
(`CompatibleModelsSection`, `AddCompatibleModal`, `EditCompatibleNodeModal`
→ `/api/provider-nodes`), passthrough models, custom headers
(`CustomConfigCard`/`CustomHeadersCard` → `/api/providers/{id}/overrides`),
catalog sync (`/api/models/catalog-sync`), suggested models
(`/api/providers/suggested-models`), test-batch (`/api/providers/test-batch`),
per-model test (`/api/providers/{id}/test`, `/test-models`).
**Parity: YES.** (OpenProxy adds `SimulationModeToggle`, `CatalogSyncCard`.)

## 5. Usage view

**Both**: `/dashboard/usage` with period segmented control
(today/24h/7d/30d/60d/all) and tabs `overview|logs|details` synced to
`?tab=` (`9router usage/page.js:19-40`; OpenProxy `UsagePageClient.tsx`).
- Overview: `OverviewCards`, `UsageChart`, `TopModelsChart`,
  `ProviderBarChart`, `ProviderTopology`, `ProviderBreakdownTable` (OP),
  `CompressionStats` (OP).
- Logs: `UsageTable` + `RequestLogger` (`/api/usage/logs`,
  `/api/usage/request-logs`).
- Details: `RequestDetailsTab` (`/api/usage/request-details`).
- Data: `/api/usage/{stats,chart,daily,history,providers,summary}` +
  `/api/usage/stream` (SSE live).
- `/dashboard/quota` renders `ProviderLimits` in both: per-connection quota
  cards (`ProviderLimitCard`, `QuotaProgressBar`, `QuotaTable`),
  claude/codex reset-credit actions, balance lookups, auto-ping schedule
  (`AutoPingScheduleModal`, `/api/quota/*`).
**Parity: YES.**

## 6. Tunnel / endpoint exposure

**Both**: `/dashboard/endpoint` (dashboard home) — endpoint URLs per format,
API-key CRUD + `KeyAccessControls` (per-key model allow/deny via
`/api/keys/{id}` access field), tunnel enable/disable
(`/api/tunnel/enable|disable|status`), Tailscale install/check/enable with
browser OAuth consent + health polling (`/api/tunnel/tailscale-*`),
security warnings, browser-side ping debounce.
**Parity: YES** (OpenProxy's version is larger — 1799 vs ~1336+components —
and includes the full Tailscale connect flow).

## 7. Proxy pool relay deploy

**9router**: `/dashboard/proxy-pools` → deploy modals for Vercel,
Cloudflare, Deno, **Netlify** → `/api/proxy-pools/{vercel,cloudflare,deno,
netlify}-deploy`.
**OpenProxy**: same page minus Netlify (`ProxyPoolsPageClient.tsx:375-446`).
**Gap: Netlify (P1).**

## 8. Web-cookie provider login (9router-only flow)

**9router only**: provider detail → `WebLoginButton` → modal with profile
picker → `GET /api/providers/web-login` (list providers/profiles) →
`POST /api/providers/web-login` starts headed-browser session → UI polls
`GET /api/providers/web-login?provider=X` showing stages
(opening → waiting → saving) → server auto-creates connection via
`fetchWebIdentity`.
**OpenProxy: does not exist (P0).**

## 9. CLI tool configuration

**Both**: `/dashboard/cli-tools` grid (28 identical tools) →
`/dashboard/cli-tools/[toolId]` per-tool card: endpoint preset select,
API-key select, base-URL select, model mapping, per-tool settings
(`GET/PUT /api/cli-tools/{tool}-settings`), `all-statuses`, Cowork MCP
registry/tools + `McpMarketplaceModal`, MITM link/server cards, sudo
password prompts, cloud-key selection (`cloudEnabled`).
**Parity: YES** (OpenProxy backend adds continue/cursor/roo/devin/execute/
help/run endpoints).

## 10. Settings-adjacent flows

- Translator playground: both (`/dashboard/translator`, gated by
  `enableTranslator`).
- Token saver / RTK / compression / payload rules / Headroom: both
  (OpenProxy split into more pages).
- DB backups, pricing, skills, console log, MITM, PXPIPE, media providers,
  basic chat, profile (password change, sessions, shutdown, machine ID):
  both.
- Update: 9router = manual copy-command + shutdown countdown in Sidebar;
  OpenProxy = auto-update via `/api/version/update` + status polling.
  Equivalent outcome, different mechanism.
