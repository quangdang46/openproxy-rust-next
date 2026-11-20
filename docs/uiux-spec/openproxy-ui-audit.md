# OpenProxy UI Audit — Gap Analysis

Compares `reference/openproxy/web/src` (Astro/React, commit `0cc2282`)
against `reference/9router/src` (Next.js, commit `1855aa4`).

## Headline finding

The OpenProxy dashboard is a **near-complete TypeScript port** of the 9Router
dashboard: every 9router dashboard route has a counterpart, and the shared
component set is 1:1 (`.js` → `.tsx`). OpenProxy additionally ships pages 9router
lacks (`db-backups`, `compression`, `payload-rules`, richer
`providers/new` wizard, `CatalogSyncCard`, `CustomHeadersCard`,
`SimulationModeToggle`, `FreeTierLimits`). The Rust backend
(`src/server/api/mod.rs`, ~370 routes) also covers nearly all dashboard APIs.

The real gaps are a small set of specific features — mostly ones whose
*backend* was never ported, so the UI has nothing to call.

## Method

- Enumerated both page trees (`find … -name page.js` / `*.astro`).
- Extracted every `/api/*` path literal from both frontends and diffed
  (`comm -23`): ~21 9router-referenced paths absent from OpenProxy web —
  most are upstream provider URLs or server-internal, filtered below.
- Cross-checked suspicious endpoints against Rust routes
  (`grep '"/api/…"' src/server`).
- Diffed feature constants: `ttsProviders`, `cliTools` (28/28 tools identical),
  provider lists (9router builds UI providers dynamically from the open-sse
  registry; OpenProxy uses a static `providers.ts` — drift risk, not a missing
  feature per se).

## Confirmed gaps (UI + backend missing)

### G1. Web-login / browser cookie capture — MISSING

- 9router: `src/app/(dashboard)/dashboard/providers/components/WebLoginButton.js`,
  rendered from `providers/components/ConnectionsCard.js` and
  `providers/[id]/page.js`; backend `src/app/api/providers/web-login/route.js`
  + `open-sse/services/webLogin.js`, `webLoginConfig.js`, `webIdentity.js`.
- OpenProxy: **zero** references to `web-login`/`webLogin` in `web/src` or
  `src/`; no `/api/providers/web-login` route in Rust.
- Impact: the six web-cookie providers (`grok-web`, `chatgpt-web`,
  `gemini-web`, `muse-web`, `deepseek-web`, `uc-web`) cannot be added through
  the UI at all. This is the only interactive login flow 9router has that
  OpenProxy lacks entirely.
- Effort: HIGH (needs a headed-browser capture service in Rust or a delegated
  helper; UI is a modal + status poll, moderately sized).

### G2. Netlify relay deploy — MISSING

- 9router: `proxy-pools/page.js` `handleNetlifyDeploy` (~line 481) →
  `POST /api/proxy-pools/netlify-deploy` (`src/app/api/proxy-pools/netlify-deploy/route.js`).
- OpenProxy: `ProxyPoolsPageClient.tsx` implements only Vercel
  (`:375`), Cloudflare (`:400`), Deno (`:425`); Rust has
  `/api/proxy-pools/{cloudflare,deno,vercel}-deploy` but **no netlify route**
  (`src/server/api/mod.rs:335` area / `proxy_pools` module).
- Impact: one fewer relay target for proxy pools. LOW effort (mirror the
  existing deploy handlers).

### G3. CommandCode CLI auto-import — MISSING

- 9router: `AddApiKeyModal.js:60-80` `handleCommandCodeAutoImport` →
  `GET /api/oauth/commandcode/auto-import`
  (`src/app/api/oauth/commandcode/auto-import/route.js`), reads
  `~/.commandcode/auth.json`.
- OpenProxy: `commandcode` exists in `shared/constants/providers.ts:279`
  (API-key notice only); no auto-import call in `AddApiKeyModal.tsx`, no
  `/api/oauth/commandcode/*` route in Rust.
- Impact: users must paste the `user_...` key manually. LOW effort
  (read a JSON file, return key — same pattern as existing
  `cursor/kiro/zed/xiaomi-mimo` auto-imports in `src/server/api/oauth.rs`).

### G4. TTS example-card config gaps — PARTIAL

- 9router `shared/constants/ttsProviders.js` has 21 provider entries;
  OpenProxy `shared/constants/ttsProviders.ts` has 18 — missing:
  - `selfhosted-tts` (voiceSource `manual`, model+voice depend on server)
  - `gemini` (`hasLanguageHint`, `voicesPerModel`, `gemini-tts-models/voices`)
  - `xiaomi-mimo` (`hasStyleInput`, `languageOptions`, style/voice instructions)
- OpenProxy providers.ts still advertises these as TTS providers
  (`gemini` serviceKinds includes `"tts"` at `providers.ts:42`;
  `xiaomi-mimo` `:163`; `selfhosted-tts` `:294`), and the Rust backend
  implements Gemini TTS (`src/core/media/tts/gemini.rs`,
  `src/server/api/media_providers.rs:990-991`).
- Impact: `TtsExampleCard.tsx:34` falls back to the `edge-tts` config for
  these providers → wrong/missing fields on the media-provider detail "try
  it" card (no language hint, no style input, no manual voice entry).
  LOW effort (config-only change + verify against 9router entries).

## Verified as covered (no action)

| 9router feature | OpenProxy status |
|---|---|
| OIDC + SAML SSO login | `LoginPageClient.tsx` full port; Rust `auth/{oidc,saml}.rs`, routes `/api/auth/{oidc,saml}/{start,callback,acs,test}` |
| OAuth login + device-code + polling | `OAuthModal.tsx`, provider modals (Cursor, GitLab, IFlow cookie, Kiro ×3, XiaomiMimo, Zed), Rust `/api/oauth/{provider}/{start,device-code,poll,exchange,…}` |
| Minimax-code lease | `MinimaxLeaseButton.tsx` → `/api/oauth/{provider}/lease-connect` (Rust `oauth.rs:7519-7565`) |
| Auto-imports cursor/kiro/zed/xiaomi-mimo | Rust `oauth.rs:2350,2398,2547,7093` + UI buttons |
| Bulk imports codex/grok-cli | `BulkImportCodexModal.tsx`, `BulkImportGrokCliModal.tsx` |
| Custom header overrides | `CustomHeadersCard.tsx` (= 9router `CustomConfigCard`) → `/api/providers/{id}/overrides` |
| Provider nodes / compatible models | `EditCompatibleNodeModal`, `CompatibleModelsSection`, `AddCompatibleModal`, `PassthroughModelsSection` |
| Usage/quota/request logs | Full port incl. `ProviderLimits`, `RequestDetailsTab`, `/api/usage/{stats,chart,history,logs,request-details,request-logs,stream,daily,summary,providers}` |
| Tunnel + Tailscale | `EndpointPageClient.tsx:622-830+` full connect/install/health-ping flow; Rust `/api/tunnel/tailscale-*` |
| Translator playground | `TranslatorPageClient.tsx` + `/api/translator/{load,save,translate,send,console-logs(/stream),formats}` |
| Token saver / RTK / compression | `TokenSaverPageClient.tsx` + extra `/dashboard/compression`, `/dashboard/payload-rules` pages |
| Proxy pool deploys | Vercel/Cloudflare/Deno present (Netlify missing — G2) |
| MCP marketplace | `McpMarketplaceModal.tsx` wired in `CoworkToolCard.tsx`; Rust `/api/mcp`, `/api/mcp/{plugin}/{sse,message}`, `/api/mcp-server/*` |
| CLI tools config | All 28 tools identical (`cliTools.ts` vs `cliTools.js`); extra Rust endpoints (continue/cursor/roo/devin/execute/help/run) |
| Media providers (all kinds) | All pages ported; TTS config gap = G4 |
| In-app update | Different mechanism: OpenProxy auto-updates via `/api/version/update` + updater status port; 9router manual copy-command + `/api/version/shutdown`. Equivalent UX, INTENTIONAL difference |
| Cloud sync (NineRemote) | Server-side in both (Rust `cloud_sync.rs`, `cloud_credentials.rs`); OpenProxy `cloudSyncScheduler.ts`/`initializeCloudSync.ts` are dead code — harmless but should be wired or removed |
| Skills, console log, MITM, PXPIPE, basic-chat, pricing, profile, landing | Direct ports; OpenProxy profile/shutdown uses `/api/dashboard/shutdown` (equivalent to 9router `/api/version/shutdown`) |
| Password reset | Not a UI feature in 9router either (`/api/auth/reset-password` is ops-only; OpenProxy surfaces `openproxy auth reset-password` CLI hint in `auth.rs:142`) |

## Structural differences to note

- **Provider catalog source**: 9router builds `AI_PROVIDERS` UI entries
  dynamically from the open-sse provider registry
  (`src/shared/constants/providers.js` `buildProviderEntry`). OpenProxy uses a
  static `web/src/shared/constants/providers.ts` (~800 lines). Any provider
  added to the Rust backend must be manually mirrored here — drift risk for
  future provider work, not a current gap.
- **Update flow**: see table above — intentional divergence.
- **Dead client code**: `initializeCloudSync.ts`, `cloudSyncScheduler.ts`
  never imported; `NineRemoteButton.tsx` exported but unused (only
  `NineRemotePromoModal` is wired in `Sidebar.tsx:404`).
- **9router-only API paths not in OpenProxy UI** (reviewed, mostly N/A):
  `/api/models/test/ping` (server-internal to test-models),
  `/api/pricing/defaults` (internal to `/api/pricing`),
  `/api/tunnel/register` (internal cloudflare manager),
  `/api/init` (exists in Rust), `/api/auth/session` (Rust has
  `/api/auth/session/{id}` + `/api/auth/sessions` — parity),
  `/api/oauth/{agent-key,device/code,getUserInfo}` (upstream provider URLs,
  not dashboard APIs), `/api/balance` (ollama upstream), `/api/cloud`,
  `/api/sts`, `/api/relay` (cloud-sync internals — Rust equivalents exist).

## UNKNOWN / needs verification

- Whether Rust `cloud_sync.rs` fully replaces the browser-side sync scheduler
  9router-era clients may have relied on — the dead scheduler files suggest
  the port intended client sync but never wired it. Verify against
  `docs/behavioral-spec` cloud-sync entries before deciding.
- Whether `selfhosted-tts`/`gemini`/`xiaomi-mimo` TTS actually work
  end-to-end in Rust (backend code exists; not runtime-verified here).
- `ollama-local` TTS entry was rewritten (lost `defaultFormat`/`formatOptions`
  wav|pcm fields present in 9router) — verify intended.
