//! Design: Web-Login Service (browser-assisted credential capture)

Status: DRAFT — for owner review. P0 feature gap vs 9Router.

## 1. Problem

9Router can obtain session credentials for browser-based ("web-cookie")
providers by opening a real, headed Chrome window on the user's machine,
letting the user log in by hand (including Cloudflare challenges), polling
until required auth tokens appear, then persisting the cookie jar as a
provider connection. OpenProxy currently only supports *manual paste* of a
cookie/token for these providers. Users cannot complete login without
DevTools.

## 2. Reference behavior (9Router)

Source: `js/9router/open-sse/services/webLogin.js`, `webLoginConfig.js`,
`src/app/api/providers/web-login/route.js`,
`src/app/(dashboard)/dashboard/providers/components/WebLoginButton.js`,
`open-sse/services/webIdentity.js`, `open-sse/utils/webCookieAuth.js`,
`open-sse/executors/browserExecutableCheck.js`, `open-sse/services/browserProfileCache.js`.

Flow:
1. `POST /api/providers/web-login {provider, profile?}` → validate against
   `WEB_LOGIN_CONFIGS`, refuse if a session for that provider is running or
   the profile dir is busy, spawn fire-and-forget `runLogin`.
2. `runLogin` lazy-loads `playwright-core` (devDep, npm-installed into
   `<DATA_DIR>/runtime` on first use), resolves system Chrome
   (`CHROME_PATH`/`NINEROUTER_BROWSER_BIN`/well-known paths), launches
   `chromium.launchPersistentContext(<DATA_DIR>/browser-profiles/<name>,
   {headless:false, args:["--disable-blink-features=AutomationControlled"]})`,
   retries once after clearing stale `Singleton*` locks.
3. Navigate to `config.loginUrl` (domcontentloaded, 60s), then poll every
   1500 ms up to 300 s: `harvest()` collects cookies matching
   `cookieDomain` into a jar (joining NextAuth `.0/.1` chunks), reads
   `localStorage` on each page for `type:"localStorage"` sources, checks
   `ready` when every non-optional tokenSource has a value passing its
   validator.
4. On ready: credential = sorted `name=value; …` cookie header, or the raw
   localStorage value when `credentialFrom:"localStorageValue"` (deepseek).
   Status → `success`; `finally` closes context, clears locks, prunes
   rebuildable Chrome caches (`browserProfileCache.js`).
5. UI polls `GET /api/providers/web-login?provider=x` every 2 s. On first
   `success` the route calls `fetchWebIdentity` (per-provider HTTP probe,
   ok/invalid/unknown tri-state); invalid → error. Otherwise upserts a
   `ProviderConnection` (`authType:"cookie"`, `providerSpecificData.
   authMethod:"web-login"`, `testStatus:"active"`, matched by email or the
   single web-login row; duplicates deleted), then drops the secret from the
   session. Response carries only status + `credentialPreview` (first 10
   chars) — never the cookie.
6. `DELETE ?provider=x` cancels; `GET` (no provider) lists supported
   providers + existing profile dirs.

Provider matrix (webLoginConfig.js:10-78): grok-web (cookie `sso`),
chatgpt-web (`__Secure-next-auth.session-token`, chunked), gemini-web
(`__Secure-1PSID` +opt `__Secure-1PSIDTS`), muse-web (`hatch_sess` +opt
hatch_*), deepseek-web (localStorage `userToken`, JSON `{"value":…}`
unwrap), uc-web (`__client` + `__client_uat>0`, Clerk).

Profiles are shared across providers (`browser-profiles/<name>`): one
Google login makes every "Continue with Google" provider a single click.
Profile names sanitized to `[a-zA-Z0-9_-]`, ≤40 chars, default `default`.

## 3. OpenProxy current state

- Cookie providers exist but are paste-only: `WEB_COOKIE_PROVIDERS`
  (web/src/shared/constants/providers.ts:313-317) + backend
  `is_web_cookie_provider` (src/server/api/mod.rs:3660-3667:
  grok-web, perplexity-web, deepseek-web, uc-web, chatgpt-web, cg).
- Credential storage is already correct: `api_key` field, `auth_type`
  "cookie", encrypted at rest via AES-256-GCM/Argon2id
  (`src/db/crypto.rs`, applied in `src/db/sqlite/repo/connection_repo.rs`).
- Identity probes already ported: `src/server/api/provider_validate.rs`
  (validate_*_web_session fns) and `provider_connection_test.rs`
  (test_*_web_connection). `src/core/utils/web_cookie.rs` ports
  cookieJar/decodeJwtPayload.
- Executors exist for grok-web/perplexity-web (grok_web.rs), uc-web,
  deepseek-web, veoaifree-web, chatgpt-web (cookie header helper).
  gemini-web and muse-web are catalogued but executors not yet ported
  (media.rs:2545 comment) — web-login for them is still useful once those
  land, and the captured credential format is identical (cookie header).
- No browser automation anywhere: no playwright/chromium/CDP dep in
  Cargo.toml.
- API surface to mirror: `src/server/api/oauth.rs:7759-7845` route-table
  style; connection create/update via `POST /api/providers` (mod.rs) and
  `PUT /api/providers/{id}` (admin_items.rs).
- UI surfaces: ProvidersPageClient.tsx:989-1014 (cookie provider cards),
  ProviderDetailPageClient.tsx:1833-1909 (connection buttons; precedent:
  IFlowCookieModal, MinimaxLeaseButton), AddApiKeyModal.tsx,
  ConnectionsCard.tsx.

## 4. Proposed architecture

Recommendation: **in-process Rust service driving the system Chrome via
CDP**, with a thin Node-free design consistent with "no Node backend" goal.

Options considered:
- A) Keep 9Router's approach: Node/Playwright sidecar. Rejected for the
  final product (GOAL.md forbids Node backend), acceptable only as a
  temporary bridge.
- B) Rust + `chromiumoxide` (CDP client crate) launching system Chrome
  with `--remote-debugging-port=0` and a persistent `--user-data-dir`.
  **Recommended.** No bundled browser download; reuses installed Chrome
  (9Router already prefers system Chrome). Headed mode required — this is
  inherently a desktop-app feature.
- C) Drive Chrome via raw CDP over WebSocket (tokio-tungstenite already a
  dep). More work; fallback if chromiumoxide proves unmaintained.

Components:
1. `src/web_login/` module in the openproxy crate (or a `rust/web-login`
   crate later):
   - `config.rs` — port of `WEB_LOGIN_CONFIGS` + `getWebLoginConfig`/
     `listWebLoginProviders` (6 providers, same fields: loginUrl,
     cookieDomain, tokenSources[{type,name,names?,optional?,validate*}],
     credentialFrom).
   - `session.rs` — session map (DashMap already a dep), statuses
     running/success/error/timeout/cancelled, busyProfiles equivalent
     (one active browser per profile dir), 1500 ms poll / 300 s timeout
     parity.
   - `browser.rs` — launch persistent context equivalent: spawn Chrome
     `--user-data-dir=<data>/browser-profiles/<name> --remote-debugging-port=0
     --no-first-run --disable-blink-features=AutomationControlled`,
     parse `DevTools listening on ws://…` from stderr, connect CDP.
     Implement: navigate, poll `Network.getAllCookies` (or
     `Storage.getCookies`), `Runtime.evaluate` for localStorage scan,
     cookie-domain filter + `.0/.1` chunk join, ready-check + validators.
   - `harvest.rs` — port of `harvest()`/`findCookieValue`/`matchesDomain`
     (webLogin.js:30-101). Validators ported per provider (deepseek token
     length/JSON unwrap, uc-web `__client_uat>0`).
   - `identity.rs` — port of `webIdentity.js` PROBES not already covered;
     reuse existing `provider_validate.rs`/`provider_connection_test.rs`
     probe code where it exists (dedupe: have web-login call the same
     validation path the Test button uses).
   - `profiles.rs` — profile dir listing + `browserProfileCache` prune
     port (CACHE_DIRS list, webLogin.js callers).
2. API routes (admin-protected, same auth tier as `/api/providers`):
   - `GET /api/providers/web-login` → `{providers, profiles}`
   - `GET /api/providers/web-login?provider=` → status; persists on first
     success (upsert connection, `authMethod:"web-login"` in
     provider_specific_data, match-by-email/dedupe parity)
   - `POST /api/providers/web-login {provider, profile?}` → 202
   - `DELETE /api/providers/web-login?provider=` → cancel
   Mount in `src/server/api/mod.rs` admin router near oauth::routes().
3. Data dir: `<DATA_DIR>/browser-profiles/` — resolve via existing db
   paths logic. Env overrides: `OPENPROXY_BROWSER_BIN` / `CHROME_PATH`
   (parity with CHROME_PATH/NINEROUTER_BROWSER_BIN).
4. Credential handoff: session holds credential in memory only; on save,
   write via the same `encrypt_connection` path as normal connection
   create (`connection_repo.rs`), never return it in API responses
   (only `credentialPreview` first 10 chars, per route.js:113).

## 5. UI integration (reference/openproxy/web)

- New `WebLoginButton.tsx` under `web/src/components/providers/` (Astro +
  React islands, same style as `MinimaxLeaseButton.tsx`): modal with
  profile picker (localStorage `weblogin:profile:<id>`), stage indicator,
  2 s polling, cancel via DELETE. Port of WebLoginButton.js semantics.
- Mount in `ProviderDetailPageClient.tsx` connection-buttons block
  (~line 1869, next to MinimaxLeaseButton/IFlowCookieModal) for providers in
  a `WEB_LOGIN_PROVIDERS` set, and optionally on the cookie-provider cards
  in `ProvidersPageClient.tsx` (989-1014).
- `WEB_LOGIN_PROVIDERS` client set mirrors server config keys (server
  stays authoritative — 9router does the same, WebLoginButton.js:8-17).
- Rebuild note: `web/dist` must be rebuilt (`pnpm build`) for changes to
  appear (per reference/openproxy/AGENTS.md).

## 6. Provider coverage phasing

- P0 (this feature): providers whose executors already exist in OpenProxy
  AND have web-login configs: **grok-web, chatgpt-web, deepseek-web,
  uc-web**. (perplexity-web has an executor but no 9Router web-login
  config — its session token equals the NextAuth cookie; decide whether to
  add a config entry; UNKNOWN, needs owner call.)
- P1: gemini-web, muse-web — blocked on executor ports (catalog entries
  exist; media.rs:2545). Configs can ship now, buttons gated until
  executors land.
- Out of scope: veoaifree-web (no auth), perplexity-web (no upstream
  config), sdwebui/comfyui (local).

## 7. Security notes

- The credential (full cookie jar / session token) is a bearer secret:
  store only via the encrypted `api_key` path; never log it; API returns
  only a 10-char preview. Session map must not serialize credentials.
- Headed browser on the server host means the *user's own machine* in the
  desktop deployment model — fine. If OpenProxy ever runs headless
  (server/Docker), headed login cannot work: return a clear error
  (9Router classifies missing X server / missing Chrome as
  non-retryable host errors — browserExecutableCheck.js:59-70). Document
  `isMissingDisplay`-style classification so it doesn't trip provider
  circuit breakers.
- Browser profile dirs contain live session state (cookies, Local
  Storage) — treat `<DATA_DIR>/browser-profiles/` as secret material:
  same permissions as the DB, excluded from exports/backups unless
  intended, never served over HTTP.
- `--remote-debugging-port` binds localhost only; use port 0 (ephemeral)
  and close the WebSocket immediately after launch handshake; ensure the
  CDP endpoint is never exposed (bind 127.0.0.1, reject non-loopback).
- Login windows inherit the user's Chrome profile only via the dedicated
  `browser-profiles/` dir — never point at the user's real Chrome profile.
- SSRF: `loginUrl`s are fixed config constants, not user input; profile
  name sanitization prevents path traversal (parity: sanitizeProfileName).
- Cloudflare/Turnstile: user solves challenges manually in the headed
  window — that is the point of the feature; do not attempt automation.

## 8. Effort estimate (rough, single dev)

- `web_login` core module (config + session + CDP browser + harvest +
  profiles/prune): ~3-5 days (CDP cookie/localStorage plumbing is the
  risky part; chromiumoxide API coverage for persistent contexts must be
  verified — it may require manual `Target.createBrowserContext` +
  `Storage` domain calls).
- API routes + connection upsert/dedupe parity: ~1 day.
- Identity-probe reuse/dedupe with provider_validate.rs: ~0.5-1 day.
- Web UI (WebLoginButton + mounts + providers.ts set): ~1 day + rebuild.
- Tests: unit (harvest parsing, chunk-join, validators, profile sanitize),
  integration (mock CDP? hard — likely manual/E2E on desktop), parity vs
  9Router route semantics: ~1-2 days.
- Total: ~1.5-2 weeks. Biggest unknowns: chromiumoxide persistent-context
  support and headed-Chrome-on-headless-host behavior.

## 9. Owner decisions (answered)

1. **Deployment model**: must also work on headless/server hosts. A headed
   login window cannot appear without a display — the service must classify
   missing-display/missing-Chrome as clear, non-retryable host errors
   (never tripping provider circuit breakers) and document that truly
   display-less hosts need a display solution (Xvfb/RDP) or the existing
   manual-cookie path. Where a display exists (desktop OR server with
   X11/Xvfb/RDP session), headed Chrome works identically.
2. **CDP client**: `chromiumoxide` (add the dep; verify persistent-context
   support early — may need `Target.createBrowserContext` + `Storage`
   domain calls by hand).
3. **perplexity-web**: undecided — ship the 6 upstream configs first;
   perplexity can be added later if wanted (its cookie IS the NextAuth
   session token).
4. **Re-login**: refresh the existing `authMethod:"web-login"` connection
   in place (update `api_key`), NOT 9router's dedupe-to-single-row. Match
   by provider + authMethod; if none exists, create.
5. **Scope**: OpenProxy-only implementation (no js/9router N-API port of
   webLogin.js).
6. **Browser binary**: system Chrome only — `OPENPROXY_BROWSER_BIN` /
   `CHROME_PATH` env overrides + platform well-known paths (9router
   parity). No bundled Chromium download.
