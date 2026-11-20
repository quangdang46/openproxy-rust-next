# OpenProxy Dashboard Inventory

What the OpenProxy dashboard currently does, based on the Astro + React
frontend in `reference/openproxy/web/src` (pinned commit
`0cc228248090350a37ebafbd33d25b46e9590bd9`).

Stack: Astro pages (`web/src/pages/**/*.astro`) that mount React client
components (`web/src/components/**`) inside `DashboardLayout`
(`web/src/shared/components/layouts/DashboardLayout.tsx`). API calls go to the
Rust backend over same-origin `/api/*` (`web/src/shared/utils/backendApi.ts`,
`web/src/shared/utils/api.ts`). The dashboard is served by the same Rust
binary (`AGENTS.md` dev workflow; dashboard rebuild via `cd web && pnpm build`).

## Pages (routes)

Source: `web/src/pages/**` (31 `.astro` files).

| Route | Component | Notes |
|-------|-----------|-------|
| `/` | `pages/index.astro` + `components/landing/*` | Marketing landing page (Hero, Features, FlowAnimation, HowItWorks, GetStarted, Navigation, Footer) |
| `/landing` | `pages/landing.astro` | Alternate landing entry |
| `/login` | `pages/login.astro` + `components/LoginPageClient.tsx` (480 lines) | Password login, forced password change, OIDC and SAML SSO buttons driven by `/api/auth/status` metadata (`authMode`, `ssoType`, `oidcConfigured`, `samlConfigured`, custom labels) |
| `/callback` | `pages/callback.astro` + `components/page.tsx` (`CallbackContent`) | OAuth callback relay: `postMessage` to opener (allowlisted origins), `BroadcastChannel("oauth_callback")`, `localStorage` fallback |
| `/dashboard` | `pages/dashboard.astro` → `components/EndpointPageClient.tsx` (1799 lines) | Dashboard home **is** the Endpoint & Key page (same as 9router) |
| `/dashboard/endpoint` | same `EndpointPageClient` | API endpoint URLs, API keys CRUD, tunnel (cloudflared) enable/disable, Tailscale install/connect/enable with OAuth consent flow + health pinging, MITM status, key-access controls, security warnings |
| `/dashboard/providers` | `components/providers/ProvidersPageClient.tsx` (1878) | Provider grid, connection status badges, error tags, test-batch, filters, header search store |
| `/dashboard/providers/new` | `components/ProvidersNewPageClient.tsx` (424) | "Connect Provider" wizard grouped OAuth · Free · Free Tier · API Key · Web Cookie · Compatible; supports OAuth redirect, API key, cookie value, custom compatible endpoint |
| `/dashboard/providers/[id]` | `components/providers/ProviderDetailPageClient.tsx` (2201) | Connections (add/edit/delete/test, cooldown timers, minimax lease), available models (enable/disable/custom), compatible + passthrough models, provider nodes, custom header overrides (`CustomHeadersCard`), suggested models, bulk imports (Codex, Grok CLI), auto-ping schedule, simulation mode toggle, catalog sync |
| `/dashboard/combos` | `components/CombosPageClient.tsx` (1402) | Combo CRUD, drag reorder, strategy/judge/router selection (round-robin, cheapest, fastest, quality), model picker modal, vision adapter, test model |
| `/dashboard/usage` | `components/usage/UsagePageClient.tsx` (122) + `UsageAnalyticsGrid`, `OverviewCards`, `UsageChart(Inner)`, `UsageTable`, `ProviderBarChart`, `TopModelsChart`, `ProviderBreakdownTable`, `ProviderTopology(+Wrapper)`, `RequestDetailsTab`, `CompressionStats`, `AutoPingScheduleModal`, `ProviderLimits/` | Period selector (today/24h/7d/30d/60d/all), tabs overview/logs/details via `?tab=` |
| `/dashboard/quota` | `components/QuotaPageClient.tsx` → `usage/ProviderLimits` | Same component as 9router quota page: per-connection quota cards, progress bars, quota table, reset actions (`/api/usage/{id}/claude-reset`, `codex-reset-credits`) |
| `/dashboard/token-saver` | `components/TokenSaverPageClient.tsx` (892) | RTK toggle, compression settings, Headroom proxy integration (`/api/headroom/*`) |
| `/dashboard/compression` | `components/compression/CompressionPageClient.tsx` | Compression stats (`/api/compression/stats`) — OpenProxy-only page (9router folds this into token-saver) |
| `/dashboard/payload-rules` | `components/PayloadRulesPageClient.tsx` (459) | Payload rules editor (`/api/settings/payload-rules`) — OpenProxy-only |
| `/dashboard/cli-tools` | `components/CLIToolsPageClient.tsx` (121) | Grid of 28 CLI tool cards (`shared/constants/cliTools.ts`), all-statuses, cloud key selection |
| `/dashboard/cli-tools/[toolId]` | `components/cli-tools/ToolDetailClient.tsx` (282) | Per-tool config: endpoint presets, API key select, base URL select, model mapping, MCP registry for Cowork, MITM cards, sudo-password flows |
| `/dashboard/console-log` | `components/ConsoleLogClient.tsx` (95) | Live console log viewer (`/api/observability/logs`, buffer in `lib/consoleLogBuffer.ts`) |
| `/dashboard/translator` | `components/TranslatorPageClient.tsx` (402) | Translator load/save/translate/send, console-log stream (`/api/translator/*`) — gated by `enableTranslator` setting in sidebar |
| `/dashboard/media-providers/[kind]` | `components/MediaProvidersKindPageClient.tsx` (312) | Provider cards per media kind (tts, stt, embedding, image, web…), connection badges, toggles, custom embedding modal |
| `/dashboard/media-providers/[kind]/[id]` | `components/MediaProvidersKindIdPageClient.tsx` (262) + `TtsExampleCard`, `SttExampleCard`, `EmbeddingExampleCard`, `GenericExampleCard` | Per-provider detail + live "try it" example cards (TTS voice picker, STT upload, embedding test) |
| `/dashboard/media-providers/combo/[id]` | `components/MediaProvidersComboIdPageClient.tsx` (420) | Media combo detail |
| `/dashboard/media-providers/web` | `components/MediaProvidersWebPageClient.tsx` (218) | Combined Web Fetch & Search provider config |
| `/dashboard/mitm` | `components/MitmPageClient.tsx` (125) | MITM proxy status/start/stop (`/api/mitm-config`, `/api/mitm/start|stop`) |
| `/dashboard/pxpipe` | `components/PxpipePageClient.tsx` (342) | PXPIPE status/logs/stats, Headroom extras (`/api/pxpipe/*`, `/api/headroom/*`) — hidden from sidebar (same as 9router) |
| `/dashboard/proxy-pools` | `components/ProxyPoolsPageClient.tsx` (1063) | Proxy pool CRUD, per-pool test, relay deploy to **Vercel / Cloudflare / Deno** (no Netlify — see gaps) |
| `/dashboard/skills` | `components/SkillsPageClient.tsx` (115) | Static skills catalog with copy-link buttons (`shared/constants/skills.ts`) |
| `/dashboard/profile` | `components/ProfilePageClient.tsx` (1699) | Profile/security: password change, sessions (`/api/auth/sessions`), machine ID, cloud sync settings, shutdown (`/api/dashboard/shutdown`), donate |
| `/dashboard/db-backups` | `components/DbBackupsPageClient.tsx` (585) | DB backup list/export/import/restore (`/api/db-backups/*`) — OpenProxy-only |
| `/dashboard/settings/pricing` | `components/PricingPageClient.tsx` (176) | Pricing table (`/api/pricing`) |
| `/dashboard/basic-chat` | `components/BasicChatPageClient.tsx` (1083) | Hidden basic chat page (not in sidebar, same as 9router) |

## Navigation

`web/src/shared/components/Sidebar.tsx` (572 lines). Sections mirror 9router:

- **Main**: Endpoint & Key (`/dashboard/endpoint`, also matches `/dashboard`),
  Providers, Combo & Vision Adapter, Usage, Quota Tracker, Token Saver,
  CLI Tools (`Sidebar.tsx:41-47`)
- **Media providers**: expandable sub-nav per `MEDIA_PROVIDER_KINDS` plus
  combined "Web Fetch & Search" item (`Sidebar.tsx:31-32, 253-290`)
- **Advanced**: Console Log, Translator (hidden unless `enableTranslator`),
  Proxy Pools, Skills (`Sidebar.tsx:51-57, 323`)
- Footer: language switcher link, profile link, 9Remote promo modal
  (`NineRemotePromoModal`), version + update flow (`/api/version`,
  `/api/version/update` + updater status polling on `UPDATER_CONFIG.statusPort`)

Not in sidebar but reachable: `/dashboard/pxpipe`, `/dashboard/basic-chat`,
`/dashboard/mitm`, `/dashboard/media-providers/*`, `/dashboard/db-backups`,
`/dashboard/compression`, `/dashboard/payload-rules`, `/dashboard/settings/pricing`.

## Shared components (`web/src/shared/components/`)

Ported 1:1 from 9router (`.js` → `.tsx`): Avatar, Badge, Button, Card,
CapacityBadges, ChangelogModal, ComboFormModal, CursorAuthModal,
DonateModal, Drawer, EditConnectionModal, Footer, FreeTierLimits (OP-only),
GitLabAuthModal, Header(+Language/Menu/Search), IFlowCookieModal, Input,
KiroAuthModal, KiroOAuthWrapper, KiroSocialOAuthModal, LanguageSwitcher,
Loading, ManualConfigModal, McpMarketplaceModal, Modal, ModelSelectModal
(the single model picker — flagged TOP PRIORITY in `reference/openproxy/AGENTS.md`),
NineRemoteButton, NineRemotePromoModal, NoAuthProxyCard, OAuthModal,
Pagination, Portal, PricingModal, ProviderIcon, ProviderInfoCard,
RequestLogger, SegmentedControl, Select, Sidebar, SmartPolicyModal,
ThemeProvider/Toggle, Toggle, Tooltip, UsageStats, XiaomiMimoAuthModal,
ZedAuthModal, `AnthropicSpike` (OP-only), layouts (AuthLayout,
DashboardLayout).

## State & services

- Stores (`web/src/store/`): catalogStore, headerSearchStore,
  notificationStore, providerStore, settingsStore, themeStore, userStore.
- Services (`web/src/shared/services/`): `initializeApp.ts` (tunnel/tailscale/
  MITM resume, quota auto-ping client tick, watchdog), `initializeCloudSync.ts`
  and `cloudSyncScheduler.ts` — **present but never imported** (dead code;
  cloud sync is server-side via Rust `src/server/api/cloud_sync.rs`).
- Utils (`web/src/shared/utils/`): api, apiKey, backendApi, bulkAdd,
  capacityAdapterPool, clineAuth, cloud, connectionStatus, machine/machineId,
  modelMarkers, modelSearchFilter, providerCustomModels, providerFilterUrl,
  providerIcon, providerModelsFetcher, thinkingLevels.

## Backend API surface used

~190 distinct `/api/*` paths referenced from `web/src` (see
`openproxy-ui-audit.md` for the diff vs 9router). Rust route table:
`reference/openproxy/src/server/api/mod.rs` (~370 registered paths including
`/v1/*` gateway routes).

## Known OpenProxy-only additions vs 9router

`/dashboard/db-backups`, `/dashboard/compression`, `/dashboard/payload-rules`,
`CatalogSyncCard`, `CustomHeadersCard`, `SimulationModeToggle`,
`FreeTierLimits`, `AnthropicSpike`, `/api/models/favorites`,
`/api/batch/*`, `/api/a2a/*`, `/api/mcp-server/*`, `/api/auth/sessions`,
`/api/observability/*`, `/api/cache/stats`, extra CLI tool settings endpoints
(continue, cursor, roo, devin, execute/help/run).
