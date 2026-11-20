# 9Router UI Feature Inventory

What the 9Router dashboard UI does, based on the Next.js app in
`reference/9router/src` (pinned commit
`1855aa44473e88feac9d3f131b9c0c5fc9706b68`).

Stack: Next.js App Router. Dashboard pages live under
`src/app/(dashboard)/dashboard/**` (the `(dashboard)` group supplies
`DashboardLayout` via `src/app/(dashboard)/layout.js`). Shared UI in
`src/shared/components/**`, constants in `src/shared/constants/**`, client
services in `src/shared/services/**`, state in `src/store/**`. All API calls
hit Next.js route handlers under `src/app/api/**` (~120 route dirs) which
talk to `src/lib/db` (SQLite) and `open-sse/` (routing engine).

Note: the OpenProxy dashboard was itself ported from this UI, so this file
documents the *reference* feature set — most of it already exists in
OpenProxy. Genuinely missing items are called out in `openproxy-ui-audit.md`.

## Pages (`src/app/(dashboard)/dashboard/`)

| Route | Files | Features |
|-------|-------|----------|
| `/dashboard` | `page.js` (7 lines) | Redirects to Endpoint page (`endpoint/EndpointPageClient`) |
| `/dashboard/endpoint` | `EndpointPageClient.js` (1336) + `components/{EndpointRow,KeyAccessControls,SecurityWarning,StatusAlert,Tooltip}.js`, `endpointPing.js`, `endpointConstants.js` | Endpoint URLs per API format, API key CRUD, key access controls (model allow/deny per key), tunnel enable/disable + Tailscale check/install/enable/disable, status alerts, security warnings, browser ping health checks |
| `/dashboard/providers` | `page.js` (1047) + `components/{AddCompatibleModal,ConnectionsCard,MinimaxLeaseButton,ModelAvailabilityBadge,ModelsCard,WebLoginButton}.js`, `utils.js` | Provider grid with connection badges, add-compatible-provider modal, per-provider models card, web-login button (see below), test-batch, filters |
| `/dashboard/providers/new` | `page.js` (220) | Simple wizard: pick provider → auth method (api_key/oauth2) → credentials → enable |
| `/dashboard/providers/[id]` | `page.js` (2029) + `AddApiKeyModal.js`, `AddCustomModelModal.js`, `AutoPingScheduleModal.js`, `BulkImportCodexModal.js`, `BulkImportGrokCliModal.js`, `CompatibleModelsSection.js`, `ConnectionRow.js`, `CooldownTimer.js`, `CustomConfigCard.js`, `EditCompatibleNodeModal.js`, `ModelRow.js`, `PassthroughModelsSection.js` | Full provider detail: connections CRUD + OAuth + **CommandCode CLI auto-import** (`AddApiKeyModal.js:65` → `/api/oauth/commandcode/auto-import`), bulk import, cooldown timers, auto-ping schedule, custom header overrides (`CustomConfigCard` → `/api/providers/[id]/overrides`), compatible/passthrough models, provider nodes, minimax-code lease button, suggested models, per-model test |
| `/dashboard/combos` | `page.js` (1382) | Combo & Vision Adapter: CRUD, reorder, strategy, model picker, presets (`/api/combos/presets`), test-model |
| `/dashboard/usage` | `page.js` (77) + `components/{OverviewCards,ProviderBarChart,ProviderLimits/*,ProviderTopology,RequestDetailsTab,TopModelsChart,UsageChart,UsageTable,tokenDisplay}.js` | Period selector, tabs overview/logs/details (`?tab=`), request logger, usage charts/table, provider topology, **ProviderLimits** = quota tracker UI (per-connection quota cards, progress bars, quota table, claude/codex reset, balance lookups e.g. ollama `/api/balance`, minimax lease status) |
| `/dashboard/quota` | `page.js` (11) | Thin wrapper rendering `usage/components/ProviderLimits` |
| `/dashboard/token-saver` | `page.js` (5) + `TokenSaverClient.js` (1080) | RTK toggle (`rtkEnabled`), prompt compression via `/v1/compress`, Headroom proxy integration, code-tree-sitter AST compression options |
| `/dashboard/cli-tools` | `page.js` (7) + `CLIToolsPageClient.js` (66) + `components/*ToolCard.js` (20+ cards) + `index.js` | 28 CLI tool cards (claude, codex, opencode, kilo, hermes, droid, jcode, grok-build, copilot, cline, cowork, openclaw, deepseek-tui, antigravity, crush, forge, omp, pi, roo?, smelt, devin, continue…), endpoint presets, API-key/base-url selects, model mapping, MCP marketplace (`McpMarketplaceModal`), MITM link/server cards, per-tool guide steps |
| `/dashboard/cli-tools/[toolId]` | `ToolDetailClient.js` (207) | Tool detail/config view |
| `/dashboard/console-log` | `page.js` (8) + `ConsoleLogClient.js` (96) | Console log viewer |
| `/dashboard/translator` | `page.js` (310) | Translator playground: load/save/translate/send, console-logs stream; gated by `enableTranslator` setting |
| `/dashboard/media-providers/[kind]` | `page.js` (289) | Provider cards per media kind (tts/stt/embedding/image/…), connection badges, toggles, `AddCustomEmbeddingModal`; `COMBO_KINDS` currently empty set (combos disabled for image/tts) |
| `/dashboard/media-providers/[kind]/[id]` | `page.js` (221) + `components/{EmbeddingExampleCard,GenericExampleCard,SttExampleCard,TtsExampleCard,exampleShared}.js` | Provider detail + example/test cards |
| `/dashboard/media-providers/combo/[id]` | `page.js` (412) | Media combo detail |
| `/dashboard/media-providers/web` | `page.js` (209) | Combined Web Fetch & Search config |
| `/dashboard/mitm` | `page.js` (5) + `MitmPageClient.js` (117) | MITM proxy status/start/stop |
| `/dashboard/pxpipe` | `page.js` (5) + `PxpipeClient.js` (283) | PXPIPE + Headroom status/logs/stats/extras; hidden from sidebar |
| `/dashboard/proxy-pools` | `page.js` (1210) | Proxy pool CRUD + per-pool test + **relay deploy to Vercel, Cloudflare, Deno, and Netlify** (`handleNetlifyDeploy` ~line 481 → `/api/proxy-pools/netlify-deploy`) |
| `/dashboard/skills` | `page.js` (112) | Static skills catalog, copy-link buttons |
| `/dashboard/profile` | `page.js` (1702) | Password change, shutdown (`/api/version/shutdown`), machine ID, settings |
| `/dashboard/basic-chat` | `page.js` + `BasicChatPageClient.js` (967) | Hidden basic chat (not in sidebar) |

Non-dashboard routes: `/login` (`src/app/login/page.js`, 271 lines — password
+ OIDC + SAML SSO with `authMode`/`ssoType`/labels from `/api/auth/status`),
`/callback` (`src/app/callback/page.js`, 150 — OAuth relay via postMessage +
BroadcastChannel + localStorage), `/dashboard/settings/pricing`
(`src/app/dashboard/settings/pricing/page.js`, 172), `/` landing
(`src/app/landing/**`), `src/app/page.js`.

## Sidebar nav (`src/shared/components/Sidebar.js`, 463 lines)

Same structure as OpenProxy's: Endpoint & Key, Providers, Combo & Vision
Adapter, Usage, Quota Tracker, Token Saver, CLI Tools / Console Log,
Translator (behind `enableTranslator`), Proxy Pools, Skills; media-provider
sub-nav + combined "Web Fetch & Search"; commented-out entries for
basic-chat and pxpipe; external links to `https://9remote.cc` (NineRemote) and
`https://9english.net/`; profile link at bottom. Sidebar also contains the
**in-app update flow**: version check (`/api/version`), update modal,
manual-update panel that copies the install command and POSTs
`/api/version/shutdown` after a countdown (`Sidebar.js:80-107, 365-434`).

## Notable features present in 9Router UI

1. **Web-login (browser cookie capture)** — `providers/components/WebLoginButton.js`
   + `src/app/api/providers/web-login/route.js` +
   `open-sse/services/webLogin{,Config}.js`. For web-cookie providers
   (`grok-web`, `chatgpt-web`, `gemini-web`, `muse-web`, `deepseek-web`,
   `uc-web` — `WEB_LOGIN_PROVIDERS` set, WebLoginButton.js:11-18): opens a
   headed Chrome on a shared browser profile, user logs in manually, cookies
   are harvested server-side; UI only polls session status and shows
   stage indicator (opening → waiting → saving). Profile picker persisted in
   `localStorage` (`weblogin:profile:<provider>`). Rendered inside
   `providers/components/ConnectionsCard.js` and `providers/[id]/page.js`.
2. **CommandCode CLI auto-import** — `AddApiKeyModal.js:60-80` calls
   `GET /api/oauth/commandcode/auto-import` to pull the API key from the local
   Command Code CLI (`~/.commandcode/auth.json`).
3. **Netlify relay deploy** — `proxy-pools/page.js` `handleNetlifyDeploy`
   (~line 481) → `POST /api/proxy-pools/netlify-deploy`.
4. **TTS example-card provider configs** — `shared/constants/ttsProviders.js`
   (623→ actually ~170 lines) covers 21 providers including `selfhosted-tts`
   (voiceSource `manual`), `gemini` (hasLanguageHint, voicesPerModel),
   `xiaomi-mimo` (hasStyleInput, languageOptions), `ollama-local`
   (defaultFormat/formatOptions wav|pcm).
5. **OIDC + SAML SSO login** — `src/app/login/page.js` + `src/app/api/auth/{oidc,saml}/**`.
6. **Provider auto-imports** — cursor, kiro, zed, xiaomi-mimo auto-import;
   codex/grok-cli bulk-import; minimax-code lease (`MinimaxLeaseButton`).
7. **MCP marketplace** — `McpMarketplaceModal` + `/api/mcp/[plugin]` routes,
   surfaced in Cowork tool card.
8. **In-app self-update UX** — Sidebar update modal + manual install-command
   panel (`/api/version/update`, `/api/version/shutdown`).
9. **Cloud sync (NineRemote)** — `NineRemoteButton`, `NineRemotePromoModal`,
   server-side `/api/cloud`, `/api/sync`-style sync in `src/lib`; cloud
   settings surfaced via `cloudEnabled` in cli-tools cards.
10. **Dashboard guard tiers** — `src/dashboardGuard.js`: PUBLIC_API_PATHS,
    ALWAYS_PROTECTED, PROTECTED_API_PATHS, LOCAL_ONLY_PATHS (process-spawning
    endpoints restricted to localhost).

## API surface (dashboard-facing)

~120 `src/app/api/**` route dirs. Categories: auth (login/logout/status/
oidc/saml/reset-password), keys, providers (+[id], client, kilo,
suggested-models, test-batch, validate, **web-login**), provider-nodes,
proxy-pools (+cloudflare/deno/**netlify**/vercel-deploy), combos (+presets),
models (alias/availability/catalog-sync/custom/disabled/test), usage
(stats/chart/history/logs/providers/request-details/request-logs/stream/
[connectionId]), oauth (per-provider + generic `[provider]/[action]` +
codex/cursor/commandcode/gitlab/grok-cli/iflow/kiro/xiaomi-mimo/zed special
routes), cli-tools (per-tool settings + all-statuses), media-providers/tts
voices, mcp/[plugin], translator, tunnel (+tailscale-*), pxpipe, headroom,
settings (+database/proxy-test/require-login), tags, pricing, locale,
init, health, shutdown, version(+update/shutdown), cloud sync, v1/v1beta
(LBM gateway — proxied, not dashboard UI).
