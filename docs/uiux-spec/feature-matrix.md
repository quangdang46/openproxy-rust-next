# Feature Matrix — OpenProxy UI ↔ 9Router capabilities ↔ Rust backend ↔ CLI

Verified against source on this checkout. The earlier `openproxy-ui-audit.md`
and `missing-features.md` are **stale**: all four "confirmed gaps" they listed
(WebLogin, Netlify deploy, CommandCode auto-import, TTS config) have since
landed, and the dead cloud-sync client files were removed. This document
supersedes their gap lists; the audit's structural notes remain valid.

Sources:

- OpenProxy UI: `reference/openproxy/web/src` (Astro + React + TS)
- 9Router reference: `js/9router/src` (Next.js dashboard + `src/app/api/**`),
  `js/9router/open-sse`
- OpenProxy backend: `reference/openproxy/src` (Rust/axum)
- OpenProxy CLI: `reference/openproxy/src/cli`

Status legend: `covered` · `ui-only` (UI exists, backend missing) ·
`backend-only` (backend/CLI exists, no UI) · `missing-both` ·
`intentional-diff`.

---

## 1. OpenProxy UI inventory

Every dashboard page and the backend endpoints it calls. All calls are
same-origin `/api/*` or `/v1/*` against the Rust server
(`reference/openproxy/src/server/api/mod.rs:80-466` assembles public /
protected(v1) / admin / remaining routers).

| Page (route) | Component | Backend endpoints called |
|---|---|---|
| `/` landing | `src/pages/index.astro`, `landing.astro`, `components/landing/*` | none (static) |
| `/login` | `LoginPageClient.tsx` | `POST /api/auth/login`, `GET /api/auth/status`, `POST /api/auth/password`, `GET /api/settings`, OIDC `GET /api/auth/oidc/login`, SAML `GET /api/auth/saml/start` |
| `/callback` | `pages/callback.astro` | OAuth postMessage relay (no direct API) |
| `/dashboard` (root) | `pages/dashboard.astro` → `EndpointPageClient.tsx` | `/api/keys` CRUD, `/api/settings`, `/api/tunnel/{enable,disable,status}`, `/api/tunnel/tailscale-{check,install,enable,disable}`, `/api/auth/password`, `/api/auth/sessions` (via shared utils) |
| `/dashboard/providers` | `providers/ProvidersPageClient.tsx`, `ConnectionsCard.tsx`, `ModelsCard.tsx` | `GET/POST /api/providers`, `GET/PUT/DELETE /api/providers/{id}`, `/api/providers/validate`, `/api/providers/test-batch`, `/api/provider-nodes`, `/api/provider-nodes/validate`, `/api/proxy-pools?isActive=true`, `/api/settings`, `/api/models/{alias,custom,test}`, `/api/mock/status`, OAuth start/poll via `/api/oauth/{provider}/...`, `GET/POST /api/providers/web-login` (WebLoginButton) |
| `/dashboard/providers/new` | `ProvidersNewPageClient.tsx` | `POST /api/providers`, `GET /api/oauth/{provider}/start` |
| `/dashboard/providers/[id]` | `providers/ProviderDetailPageClient.tsx` + `AddApiKeyModal`, `AddCompatibleModal`, `AddCustomModelModal`, `BulkImport{Codex,GrokCli}Modal`, `CompatibleModelsSection`, `ConnectionRow`, `CooldownTimer`, `CustomHeadersCard`, `EditCompatibleNodeModal`, `MinimaxLeaseButton`, `ModelRow`, `ModelsCard`, `PassthroughModelsSection`, `SimulationModeToggle`, `WebLoginButton`, `AutoPingScheduleModal` | `/api/providers` CRUD + `/{id}/models`, `/{id}/test`, `/api/models/{alias,custom,disabled,favorites}`, `/api/provider-nodes`, `/api/providers/{id}/overrides` (CustomHeadersCard), `/api/oauth/**` incl. cursor/kiro/zed/xiaomi-mimo auto-import, codex+grok-cli bulk-import, commandcode auto-import (`AddApiKeyModal.tsx:85`), kiro social-authorize/exchange, `{provider}/lease-connect` (minimax), `/api/quota/auto-ping/tick`, web-login GET/POST, `/api/proxy-pools?isActive=true` |
| `/dashboard/combos` | `CombosPageClient.tsx`, `ComboFormModal` | `/api/combos` CRUD, `/api/combos/{id}`, `/api/combos/{id}/health`, `/api/combos/presets` (GET/POST), `/api/combos/test-model`, `/api/providers`, `/api/settings` |
| `/dashboard/usage` | `usage/UsagePageClient.tsx` + `OverviewCards`, `UsageChart(Inner)`, `UsageTable`, `ProviderBarChart`, `TopModelsChart`, `ProviderTopology`, `ProviderLimits/*` (incl. `AutoPingScheduleModal`, `QuotaProgressBar`, `QuotaTable`), `RequestDetailsTab`, `CompressionStats` | `/api/usage/{stats,summary,chart,daily,history,providers,logs,request-logs,request-details,stream}`, `/api/usage/{connectionId}`, `/api/usage/{connectionId}/claude-reset`, `/api/usage/{connectionId}/codex-reset-credits`, `/api/compression/stats`, `/api/quota/auto-ping/tick`, `/api/settings` (auto-ping schedule keys) |
| `/dashboard/quota` | `QuotaPageClient.tsx` → `ProviderLimits` | same `/api/usage/*` + quota endpoints as usage page |
| `/dashboard/token-saver` | `TokenSaverPageClient.tsx` | `/api/settings` (rtk/headroom keys), `/api/headroom/{status,start,stop,restart,extras,proxy/*}` |
| `/dashboard/compression` | `compression/CompressionPageClient.tsx` | `/api/compression/stats?period=` |
| `/dashboard/payload-rules` | `PayloadRulesPageClient.tsx` | `/api/settings/payload-rules`, `/api/settings/system-prompt` |
| `/dashboard/translator` | `TranslatorPageClient.tsx`, `ConsoleLogClient.tsx` | `/api/translator/{load,save,translate,send,formats}`, `/api/translator/console-logs`, `/api/translator/console-logs/stream` |
| `/dashboard/cli-tools` + `/[toolId]` | `CLIToolsPageClient.tsx`, `cli-tools/*ToolCard.tsx` (28 tools), `ToolDetailClient.tsx`, `MitmToolCard.tsx` | `/api/cli-tools/all-statuses`, per-tool `{tool}-settings` GET/PUT (claude, cline, codewhale, codex(+profiles), continue, cowork, crush, cursor, deepseek-tui, devin, droid, forge, grok-build, hermes(+profiles), jcode, kilo, omp, openclaw, opencode, pi, roo, smelt, copilot), `/api/cli-tools/cowork-mcp-{registry,tools}`, `/api/cli-tools/antigravity-mitm{,/alias}`, `/api/keys`, `/api/providers`, `/api/tunnel/status` |
| `/dashboard/console-log` | `ConsoleLogClient.tsx` | `/api/translator/console-logs{,/stream}`, `/api/observability/*` (via `backendApi.ts`) |
| `/dashboard/mitm` | `MitmPageClient.tsx` | `/api/mitm/{start,stop}`, `/api/mitm-config`, `/api/mitm/cert/generate`, `/api/keys`, `/api/models/alias`, `/api/providers` |
| `/dashboard/pxpipe` | `PxpipePageClient.tsx` | `/api/pxpipe/{status,health,stats,logs}` |
| `/dashboard/proxy-pools` | `ProxyPoolsPageClient.tsx` | `/api/proxy-pools` CRUD, `/{id}/test`, `/{vercel,cloudflare,deno,netlify}-deploy`, `?includeUsage=true` |
| `/dashboard/media-providers/[kind]` | `MediaProvidersKindPageClient.tsx` | `/api/providers`, `/api/provider-nodes`, `/api/combos`, `/api/providers/{id}` |
| `/dashboard/media-providers/[kind]/[id]` | `MediaProvidersKindIdPageClient.tsx` + `TtsExampleCard`, `SttExampleCard`, `EmbeddingExampleCard`, `GenericExampleCard` | `/api/provider-nodes`, `/api/providers/{id}`, TTS voices: `/api/media-providers/tts/voices?provider=` + per-provider `/api/media-providers/tts/{deepgram,elevenlabs,inworld,minimax}/voices`, `/v1/audio/speech`, `/v1/audio/transcriptions`, `/v1/embeddings` (example cards) |
| `/dashboard/media-providers/combo/[id]` | `MediaProvidersComboIdPageClient.tsx` | `/api/combos/{id}`, `/api/providers`, `/api/models/alias`, `/api/keys`, `/api/settings`, `/api/usage/logs`, `/v1/{audio/speech,images/generations,search,web/fetch}` |
| `/dashboard/media-providers/web` | `MediaProvidersWebPageClient.tsx` | `/api/providers`, `/api/combos` |
| `/dashboard/skills` | `SkillsPageClient.tsx` | none — static catalog linking to skills repo (`shared/constants/skills.ts`) |
| `/dashboard/profile` | `ProfilePageClient.tsx` | `/api/auth/{password,logout,status,sessions}`, OIDC/SAML test+metadata, `/api/settings`, `/api/settings/database`, `/api/settings/proxy-test`, `/api/dashboard/shutdown` |
| `/dashboard/db-backups` | `DbBackupsPageClient.tsx` | `/api/db-backups` CRUD, `/export`, `/import`, `/restore` |
| `/dashboard/basic-chat` | `BasicChatPageClient.tsx` (hidden) | `/api/dashboard/chat/completions`, `/api/providers`, `/api/providers/{id}/models` |
| `/dashboard/settings/pricing` | `settings/pricing.astro` → `PricingPageClient.tsx` | `/api/pricing` |
| Sidebar (global) | `shared/components/Sidebar.tsx` | `/api/version`, `/api/version/update`, updater status poll `http://localhost:{UPDATER_CONFIG.statusPort}/update/status`, `/api/settings` (enableTranslator), `/api/auth/logout`; `NineRemotePromoModal` (promo only) |
| Shared | `backendApi.ts`, `api.ts`, `initializeApp.ts`, `quotaPingSchedule.ts`, stores | `/api/settings`, `/api/keys`, `/api/mitm*`, `/api/observability/*`, `/api/quota/auto-ping/tick`, `/api/tunnel/*`, `/api/locale`, `/api/init`, `/api/cloud/*` |

Backend route evidence: `reference/openproxy/src/server/api/mod.rs:80-466`
(assembly) plus per-module `routes()` in `cli_tools.rs` + `cli_tools/*.rs`,
`oauth.rs:7759+`, `usage.rs:147-174`, `media_providers.rs:1340-1372`,
`providers.rs:1414-1442`, `admin_items.rs:29-54`, `translator.rs:31-35`,
`tunnel.rs`, `mitm_config.rs` (incl. netlify-deploy at :1501),
`web_login.rs:41-42`, `pxpipe.rs:31-36`, `db_backups.rs`, `auth.rs`,
`quota_auto_ping.rs:115`, `quota_ping_schedule.rs`, `cloud_sync.rs:6`,
`cloud_credentials.rs`, `mcp.rs`, `mcp_server.rs`, `a2a.rs`, `observability.rs`,
`shutdown.rs`, `locale.rs`, `catalog_sync.rs`, `models_{alias,custom,disabled,
availability}.rs`, `provider_{filters,nodes,validate}.rs`,
`settings_payload_rules.rs`, `pricing.rs`, `tags.rs`, `chat_search.rs`,
`web_fetch.rs`, `v1beta.rs`, `headroom.rs` (admin_local_only, mod.rs:323-345),
`stt.rs`/`media.rs`/`v1_api_chat.rs` (protected v1 merges).

---

## 2. 9Router capability checklist (behavioral reference only)

From `js/9router` (Next.js dashboard `src/app/(dashboard)/dashboard/**`,
~175 `src/app/api/**/route.js` handlers, `open-sse/` engine). Grouped as
capabilities, not UI to copy.

- [x] Password + OIDC + SAML SSO login (`api/auth/{login,logout,status,password,oidc/*,saml/*}`, `login/page.js`)
- [x] API-key management incl. per-key model allow/deny (`api/keys`, KeyAccessControls on endpoint page)
- [x] Provider CRUD: connections, OAuth flows, device-code, polling, token refresh, per-provider special routes
- [x] Credential auto-imports: cursor, kiro, zed, xiaomi-mimo, **commandcode**, iFlow cookie, GitLab PAT
- [x] Bulk imports: codex (`~/.codex`), grok-cli
- [x] **Web-login browser cookie capture** for web-cookie providers (`api/providers/web-login`, `open-sse/services/webLogin*.js`, `webIdentity.js`, `browserPool.js`, `virtualDisplay.js`)
- [x] Provider nodes / compatible models / passthrough models / custom headers (overrides) / suggested models / per-model & batch tests
- [x] Model registry controls: custom models, aliases, disabled, availability, favorites, catalog-sync, test/ping
- [x] Combos + vision adapter: CRUD, reorder, strategy, presets, test-model, per-combo health
- [x] Usage dashboard: stats/chart/history/daily/summary/providers/logs/request-logs/request-details/stream + per-connection quota resets (claude-reset, codex-reset-credits)
- [x] Quota tracker (ProviderLimits) + auto-ping schedule (`quotaAutoPing`, `quotaPingSchedule`)
- [x] Token saver / RTK (`open-sse/rtk/*`: filters, caveman, ponytail, pxpipe, headroom, autodetect, systemInject) + `/v1/compress`-style stats + Headroom proxy management
- [x] Translator playground (`api/translator/*` incl. console-logs stream, formats)
- [x] CLI-tools integration: ~28 tool config cards, per-tool settings endpoints, cowork MCP registry/tools, antigravity MITM alias, execute/run/help
- [x] Media providers: TTS/STT/embeddings/image/video kinds, per-kind combos, per-provider TTS voice catalogs, `/v1` media endpoints (speech, transcriptions, embeddings, images, videos, search, systemone, web/fetch, rerank, moderations)
- [x] MITM proxy config + cert generation
- [x] Proxy pools CRUD + relay deploy to **Vercel, Cloudflare, Deno, Netlify** (`api/proxy-pools/*-deploy`, `lib/network/netlifyRelay.js`)
- [x] Tunnel enable/disable + Tailscale install/enable/disable/check
- [x] PXPIPE status/health/stats/logs **plus install/start/stop/restart lifecycle** (`api/pxpipe/{install,restart,start,stop}`)
- [x] Headroom proxy lifecycle + extras + catch-all proxy (`api/headroom/*`)
- [x] Skills catalog page (static), console-log viewer, basic-chat (hidden), endpoint/key page, profile (password, machine ID, shutdown), pricing page, locale, tags, init, health, version(+update/shutdown)
- [x] In-app self-update UX (Sidebar update modal + `/api/version/update` + external updater status port)
- [x] MCP marketplace modal + `/api/mcp/[plugin]/{sse,message}` plugin bridge
- [x] Cloud sync / NineRemote (vestigial in this snapshot: `NineRemoteButton/PromoModal` + `dashboardGuard` lists `/api/cloud`, `/api/sts`, `/api/relay` but no `src/app/api/cloud` route dir exists)
- [x] Xiaomi MiMo **two** login surfaces: ECDH `authorize/poll-status/exchange` AND cookie-session `login/start`+`login/status` (`api/oauth/xiaomi-mimo/login/*`, `lib/mimoLoginSession.js`, `src/proxy.js` relay) — the modal uses the session flow
- [x] Simulation/mock mode: **not present** in this 9router snapshot (OpenProxy extra)
- [x] A2A agent protocol, observability streams, DB backups, payload rules, compression page, catalog-sync card, simulation mode: **OpenProxy extras** (no 9router counterpart found)

---

## 3. Capability matrix

| Capability | in-9router? | in-openproxy-UI? | backend-API-exists? | CLI-exists? | status |
|---|---|---|---|---|---|
| Password login / logout / status / sessions | yes | yes (`LoginPageClient`, Endpoint/Profile) | yes `auth.rs` | yes `cli/auth.rs` | covered |
| OIDC SSO | yes | yes | yes `auth/oidc` routes | partial (`auth` cmds; OIDC is server-side) | covered |
| SAML SSO | yes | yes | yes `auth/saml` routes | same | covered |
| Password reset | ops-only route | no UI (by design) | `auth.rs:142` hint + CLI | yes `auth reset-password` (`cli/mod.rs:841`) | intentional-diff |
| API keys CRUD + per-key model ACL | yes | yes (Endpoint page, `KeyAccessControls`) | yes `mod.rs:349-352`, `admin_items.rs` | yes `key` cmds | covered |
| Provider CRUD + connection test | yes | yes | yes `providers.rs`, `provider_validate.rs` | yes `provider` cmds | covered |
| OAuth start/callback/poll/device-code/refresh/status | yes | yes (`OAuthModal` + provider modals) | yes `oauth.rs:7759+` generic + specific | yes `provider oauth {start,poll,status,refresh}` (`cli/provider_oauth.rs`) | covered |
| Credential auto-imports (cursor/kiro/zed/xiaomi-mimo/commandcode/iflow/gitlab) | yes | yes | yes `oauth.rs` (commandcode `:7222-7293`, route `:7774`; kiro social `:7798-7802`) | partial (kiro/iflow/gitlab in `provider_oauth.rs`; cursor/zed/xiaomi/commandcode auto-import **no dedicated CLI cmd found** — UNKNOWN) | covered (CLI partial) |
| Bulk imports codex/grok-cli | yes | yes (`BulkImport*Modal`) | yes `oauth.rs` routes | UNKNOWN | covered |
| Web-login browser cookie capture | yes | **yes** — `WebLoginButton.tsx`, `WEB_LOGIN_PROVIDERS` (6 providers), wired in `ConnectionsCard.tsx:485,513`, `ProviderDetailPageClient.tsx:1774,1862`, `MediaProvidersKindIdPageClient.tsx:8` | yes `web_login.rs` (`/api/providers/web-login`, `src/web_login/*`: browser/chrome/harvest/profiles/session) | **no CLI cmd found** | covered (CLI gap — interactive by nature; flag for agent-first review) |
| Provider nodes / compatible / passthrough models | yes | yes | yes `provider_nodes.rs`, `models_custom.rs`, `provider_overrides.rs` | yes `provider node`, `models` cmds | covered |
| Custom headers (overrides) | yes | yes `CustomHeadersCard.tsx` | yes `provider_overrides.rs` → `/api/providers/{id}/overrides` | via `provider`/`settings` cmds (UNKNOWN exact) | covered |
| Model controls: custom/alias/disabled/availability/favorites/catalog-sync/test | yes | yes | yes `models_*.rs`, `catalog_sync.rs`, `providers.rs:/api/models/test` | yes `models` cmds, `sync` cmd | covered |
| Combos + presets + health + test-model | yes | yes | yes `admin_items.rs`, `mod.rs:383-392` | yes `combo` cmds | covered |
| Usage dashboard (all tabs/charts/logs) | yes | yes | yes `usage.rs:147-174` incl. claude/codex reset | yes `usage`, `logs`, `quota` cmds | covered |
| Quota tracker + auto-ping schedule | yes | yes (`ProviderLimits`, `AutoPingScheduleModal`) | yes `quota_auto_ping.rs:115`, `quota_ping_schedule.rs`, settings keys | yes `quota` cmds | covered |
| Token saver / RTK / caveman / ponytail | yes | yes (`TokenSaverPageClient`) | yes `core/rtk/*`, settings keys | yes via `settings set --key rtkEnabled` + chat path uses headroom (`cli/mod.rs:1739+`) | covered |
| Headroom proxy lifecycle | yes | yes | yes `headroom.rs` (admin_local_only) | partial (used inside `chat`; no dedicated `headroom` CLI cmd found — UNKNOWN) | covered |
| PXPIPE stats/health/logs | yes | yes | yes `pxpipe.rs:31-36` | yes `pxpipe` cmd | covered |
| PXPIPE install/start/stop/restart lifecycle | yes (`api/pxpipe/{install,start,stop,restart}`) | page exists but hidden-equivalent | **no** — Rust reports `installed:false`, "not managed by OpenProxy" (`pxpipe.rs:41-90`) | no | **intentional-diff / backend-limited** — document; page hidden in 9router sidebar too |
| Compression stats page | n/a (extra) | yes | yes `usage.rs:/api/compression/stats` | via `usage`/`pxpipe` cmds (partial) | covered (OpenProxy extra) |
| Payload rules + system prompt | n/a (extra) | yes | yes `settings_payload_rules.rs` | via `settings` cmds | covered (extra) |
| Translator playground | yes | yes | yes `translator.rs` (load/save/translate/send/formats/console-logs{,/stream}) | yes `translator` cmd | covered |
| CLI-tools config (all ~28) | yes | yes (28/28 tool cards) | yes `cli_tools.rs` + 22 per-tool modules incl. cowork-mcp-registry/tools, execute/run/help | yes `tool`, `connect`, `show` cmds | covered |
| Media providers UI (kinds, combos, detail, example cards) | yes | yes | yes `media_providers.rs` + per-provider TTS voice routes `:1347-1360` | yes `media` cmd | covered |
| TTS provider config completeness (selfhosted/gemini/xiaomi-mimo/ollama-local format) | yes | **yes** — `ttsProviders.ts:80,86-97,179,189` all present | yes `core/media/tts/*` | yes `media tts` | covered (was G4 — landed) |
| `/v1` media endpoints (speech/transcriptions/embeddings/images/videos/search/rerank/moderations/systemone/web-fetch/voices) | yes | n/a (API surface) + used by example cards | yes `mod.rs:184-315`, `media.rs`, `stt.rs`, `web_fetch.rs`, `chat_search.rs` | yes `media`, `chat` cmds | covered |
| Gemini Live STT | yes (v0.5.104+) | via STT example card | yes `stt_gemini_live.rs` | via `media stt` | covered |
| MITM proxy | yes | yes | yes `mitm_config.rs` | yes `mitm` cmd | covered |
| Proxy pools CRUD + per-pool test | yes | yes | yes `mod.rs:393-396`, `mitm_config.rs` test route | yes `pool` cmds | covered |
| Proxy-pool relay deploy: Vercel/Cloudflare/Deno | yes | yes | yes `mitm_config.rs` routes | UNKNOWN (no deploy CLI cmd seen) | covered |
| Proxy-pool relay deploy: **Netlify** | yes | **yes** — `ProxyPoolsPageClient.tsx:466` + form `:1068` | yes `mitm_config.rs:1501+` `/api/proxy-pools/netlify-deploy` | UNKNOWN | covered (was G2 — landed) |
| Tunnel + Tailscale lifecycle | yes | yes (Endpoint page) | yes `tunnel.rs` (loopback-guarded) | yes `tunnel` cmds | covered |
| Console log + observability streams | yes | yes | yes `translator.rs` console-logs, `observability.rs` | yes `logs` cmd | covered |
| Skills catalog | yes | yes (static, same approach) | n/a static | n/a | covered |
| Basic chat (hidden page) | yes | yes | yes `/api/dashboard/chat/completions` | yes `chat` cmd | covered |
| Pricing page | yes | yes | yes `pricing.rs:/api/pricing` | via `settings`/`usage` (partial) | covered |
| Tags | yes | via shared utils | yes `tags.rs` | UNKNOWN | covered |
| Locale | yes | yes (i18n runtime) | yes `locale.rs` | yes `settings locale` | covered |
| DB export/import/settings-database | yes (`settings/database`) | yes (Profile) + dedicated `/dashboard/db-backups` | yes `db_backups.rs`, `mod.rs:408-410` | yes `db` cmds | covered (OpenProxy UI richer) |
| Cloud sync / NineRemote | vestigial | promo modal only; dead client files **removed** (`web/src/shared/services/` now only `initializeApp.ts`, `quotaPingSchedule.ts`) | yes `cloud_sync.rs:/api/init`, `cloud_credentials.rs:/api/cloud/{auth,model/resolve}` | yes `sync`, `db` cloud helpers | covered / intentional-diff (server-side model) |
| MCP marketplace + plugin bridge | yes | yes (`McpMarketplaceModal` in CoworkToolCard) | yes `mcp.rs`, `mcp_server.rs` | UNKNOWN (no `mcp` CLI cmd seen) | covered |
| MCP server (openproxy as MCP server) | no | n/a | yes `mcp_server.rs` | UNKNOWN | covered (OpenProxy extra) |
| A2A agent protocol | no | n/a | yes `a2a.rs`, `core/a2a.rs` | UNKNOWN | covered (OpenProxy extra) |
| Simulation/mock mode (`/api/mock/status`, SimulationModeToggle) | no | yes | yes `providers.rs:/api/mock/status`, `core/simulation/*` | UNKNOWN | covered (OpenProxy extra) |
| Guardrails | no | n/a | yes `core/guardrails` | UNKNOWN | covered (OpenProxy extra) |
| In-app self-update UX | yes (Sidebar modal + updater status port) | **stale port** — `Sidebar.tsx:114-164` still POSTs `/api/version/update` and polls `localhost:{statusPort}/update/status` | `/api/version/update` returns `{success:false}` HTTP 200 (`mod.rs:537-546`); no updater daemon in Rust | yes `settings update --check/--apply` | **broken/intentional-diff — needs UI fix** (see gap U2) |
| Xiaomi MiMo session login (`login/start` + `login/status`, region picker, cookie relay via `src/proxy.js`) | yes — used by 9router `XiaomiMimoAuthModal.js:131-172` | **no** — OpenProxy `XiaomiMimoAuthModal.tsx` uses ECDH `authorize/poll-status/exchange` + `api-key` + `auto-import` instead | **no** `login/*` routes; `mimo_account.rs` covers quota-side passToken handshake only | no | **gap — verify intent** (see gap U1) |
| Password/session management UI extras | yes | yes | yes `/api/auth/sessions`, `/api/user` | yes `auth list/whoami` | covered |

---

## 4. Updated gap list (supersedes `missing-features.md`)

### Resolved since the stale docs — do NOT re-add

| Old gap | Verified landed at |
|---|---|
| G1 Web-login | `web/src/components/providers/WebLoginButton.tsx` (full port, `WEB_LOGIN_PROVIDERS` 6 providers); backend `src/server/api/web_login.rs`, `src/web_login/{browser,chrome,harvest,profiles,session,config,identity}.rs`; wired in `ConnectionsCard.tsx`, `ProviderDetailPageClient.tsx`, `MediaProvidersKindIdPageClient.tsx` |
| G2 Netlify deploy | UI `ProxyPoolsPageClient.tsx:46,378,463-469,775,1054-1069`; backend `src/server/api/mitm_config.rs:1501+` (`/api/proxy-pools/netlify-deploy`) |
| G3 CommandCode auto-import | UI `AddApiKeyModal.tsx:79-90,379-389`; backend `oauth.rs:7195-7293` + route `:7774` |
| G4 TTS config | `ttsProviders.ts`: `selfhosted-tts`:80, `ollama-local` `defaultFormat/formatOptions`:86-97, `gemini`:179-187, `xiaomi-mimo`:189-199 |
| Dead cloud-sync client code | `web/src/shared/services/` contains only `initializeApp.ts` + `quotaPingSchedule.ts`; `NineRemoteButton` removed, only `NineRemotePromoModal` remains (`Sidebar.tsx:404`) |
| `ollama-local` TTS format fields | restored — `ttsProviders.ts:96-97` |

### Remaining / new gaps

**U1. Xiaomi MiMo session login (`login/start` + `login/status`) — MISSING (verify intent)**
- 9router: `api/oauth/xiaomi-mimo/login/{start,status}/route.js`,
  `src/lib/mimoLoginSession.js`, `src/proxy.js` (cookie-relay), used by
  `XiaomiMimoAuthModal.js:131-172` ("Browser Login — No Desktop required",
  region cluster picker, weekly-quota credential via `mimoPassToken`).
- OpenProxy: `XiaomiMimoAuthModal.tsx` calls `authorize`/`poll-status`/
  `exchange`/`api-key`/`auto-import` — the ECDH platform flow, which also
  exists in 9router's generic `[action]` route. No `login/*` handlers in
  `oauth.rs`; no `mimoLoginSession`/proxy-relay equivalent (`mimo_account.rs`
  is the quota-read handshake, not the login UI flow).
- Question to resolve: is the ECDH flow the intended replacement (then mark
  `intentional-diff`), or is the passToken session login still required for
  weekly-quota parity? `api-key` import already accepts `mimoPassToken`
  (`oauth.rs:6723+`), so the backend half-consumes it.

**U2. In-app update UX is stale/broken — UI work needed**
- `Sidebar.tsx:114-164`: on `hasUpdate` it POSTs `/api/version/update`
  (Rust returns HTTP 200 `{success:false, message:"…handled by the Rust
  binary"}`, `mod.rs:537-546`), then treats `res.ok` as success →
  `setIsDisconnected(true)` and polls a dead updater status port
  (`UPDATER_CONFIG.statusPort`, `config.ts:22`). No Rust updater daemon
  exists; CLI has `settings update --check/--apply` instead.
- Fix: either hide/disable the update button, or rewire to surface the CLI
  command / release notes. Small UI-only change.

**U3. PXPIPE lifecycle management — intentional-diff, document**
- 9router manages PXPIPE install/start/stop/restart; Rust explicitly reports
  "not managed" (`pxpipe.rs:41-90`). Both sidebars hide the page. Decide:
  keep as documented divergence or add lifecycle routes. Low impact.

**U4. Static provider catalog drift risk — structural, not a missing feature**
- `web/src/shared/constants/providers.ts` is hand-maintained while the Rust
  catalog (`core/model/provider_catalog.json`: 147 providers,
  `providerIdToAlias`:151) is the source of truth; 9router derives UI
  metadata from its registry at runtime. Recommend a build-time check or
  generator (carried over from old missing-features #6).

**U5. CLI coverage UNKNOWNs for agent-first parity**
- No CLI commands found for: web-login (interactive browser — may be
  acceptable), proxy-pool `*-deploy`, TTS voice fetching, pxpipe
  install/start/stop (N/A if U3 stays divergent), MCP marketplace browse.
  Most are covered indirectly via `settings`/`schema`/`--robot`. Audit
  `src/cli/*` against §7 of the migration plan before sign-off.

### Verified NOT missing (spot-checks against source)

- Every `/api/*` path literal extracted from `web/src` resolves to a Rust
  route (full fetch-inventory diffed against `mod.rs` + module `routes()`).
- All 9router dashboard pages have OpenProxy counterparts; OpenProxy adds
  `db-backups`, `compression`, `payload-rules`.
- OAuth surface is a superset of 9router's (adds lease-status/connect,
  start/stop-proxy, register-session, poll-status generics).

---

## 5. Recommendations (ordered by user impact)

1. **U1 — Xiaomi MiMo session login**: confirm with owner whether the ECDH
   flow replaces `login/start`+`login/status`. If not, this needs Rust work
   (cookie-session relay, `mimoLoginSession` port, proxy.js-equivalent
   egress handling) + a region-picker branch in `XiaomiMimoAuthModal.tsx`.
   Highest-impact open item.
2. **U2 — Update UX**: UI-only fix in `Sidebar.tsx` (hide button or point to
   `openproxy settings update`). Trivial; prevents a misleading "disconnected"
   state after clicking update.
3. **U5 — CLI parity audit**: run a systematic `cli` vs dashboard
   capability diff per plan §7; close any `--robot` gaps for web-login,
   deploys, and voice/model-test helpers.
4. **U4 — Catalog drift guard**: add a CI check comparing
   `provider_catalog.json` IDs against `providers.ts` keys (UI work/infra,
   no backend change).
5. **U3 — PXPIPE lifecycle**: document as intentional divergence in
   `docs/behavioral-spec/` unless product wants managed installs; no code
   needed now.
