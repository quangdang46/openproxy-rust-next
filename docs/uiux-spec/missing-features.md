# Missing Features — Prioritized List

9Router UI/UX capabilities worth adding to the OpenProxy UI, ordered by
user value vs effort. Evidence in `openproxy-ui-audit.md`.

## P0 — User-facing capability with no workaround

### 1. Web-login (interactive browser cookie capture)

- **What**: "Login via browser" button on web-cookie provider connection rows.
  Opens a headed Chrome on a shared profile, user completes the provider's
  web login manually, server harvests cookies and auto-creates the
  connection. Multi-profile picker (`default`, `grok`, `work`, …).
- **9router refs**: `src/app/(dashboard)/dashboard/providers/components/WebLoginButton.js`,
  `providers/components/ConnectionsCard.js`, `providers/[id]/page.js`,
  `src/app/api/providers/web-login/route.js`,
  `open-sse/services/webLogin{,Config}.js`, `webIdentity.js`.
- **OpenProxy status**: absent in UI and Rust.
- **Providers unlocked**: `grok-web`, `chatgpt-web`, `gemini-web`,
  `muse-web`, `deepseek-web`, `uc-web`.
- **Work**: Rust capture service (headed browser or CDP-driven cookie
  extraction) + `GET/POST /api/providers/web-login` routes + port
  `WebLoginButton` as a React component into `ConnectionsCard` /
  `ProviderDetailPageClient`.
- **Note**: largest item; may need a phased approach (single provider
  first).

## P1 — Small, high-parity wins

### 2. Netlify relay deploy for proxy pools

- **What**: fourth deploy target alongside Vercel/Cloudflare/Deno.
- **9router refs**: `src/app/(dashboard)/dashboard/proxy-pools/page.js`
  `handleNetlifyDeploy` (~line 481),
  `src/app/api/proxy-pools/netlify-deploy/route.js`.
- **OpenProxy status**: UI has 3 deploy buttons
  (`ProxyPoolsPageClient.tsx:375,400,425`); Rust lacks the route.
- **Work**: add `netlify-deploy` handler mirroring the existing three +
  deploy button in the existing modal pattern.

### 3. CommandCode CLI auto-import

- **What**: "Import from Command Code CLI" button in AddApiKeyModal for the
  `commandcode` provider; reads `~/.commandcode/auth.json`.
- **9router refs**: `AddApiKeyModal.js:60-80`,
  `src/app/api/oauth/commandcode/auto-import/route.js`.
- **OpenProxy status**: provider constant exists
  (`shared/constants/providers.ts:279`); no UI button, no Rust route.
- **Work**: `GET /api/oauth/commandcode/auto-import` in `oauth.rs` (same
  pattern as `cursor_auto_import_route` at `oauth.rs:2350`) + button in
  `AddApiKeyModal.tsx` gated on `provider === "commandcode"`.

### 4. TTS example-card config completion

- **What**: add `gemini`, `xiaomi-mimo`, `selfhosted-tts` entries to
  `web/src/shared/constants/ttsProviders.ts` mirroring
  `9router/src/shared/constants/ttsProviders.js:51-72,150-170`.
- **Impact**: correct fields on `/dashboard/media-providers/tts/[id]`
  example cards (language hint, style input, manual voice entry,
  voices-per-model).
- **Work**: config-only; verify field names against
  `TtsExampleCard.tsx` props.

## P2 — Hygiene / drift prevention

### 5. Wire or remove dead cloud-sync client code

- `web/src/shared/services/initializeCloudSync.ts` and
  `cloudSyncScheduler.ts` are never imported. Either wire into
  `initializeApp.ts` (if client-side sync is still required — see UNKNOWN
  in audit) or delete. `NineRemoteButton.tsx` is exported but unused.

### 6. Provider-catalog sync mechanism

- 9router derives UI provider metadata from the backend registry at runtime;
  OpenProxy hardcodes `providers.ts`. Add a build-time check or generator
  so provider additions in Rust don't silently miss UI metadata
  (`serviceKinds`, `ttsConfig`, `regions`, `hasOAuth`, etc.).

### 7. `ollama-local` TTS config fields

- OpenProxy's `ollama-local` TTS entry dropped `defaultFormat` /
  `formatOptions` (wav|pcm) present in 9router. Restore if the backend
  still accepts a `format` param.

## Explicitly NOT missing (do not re-add)

- OIDC/SAML login, all OAuth/device-code flows, auto-imports
  (cursor/kiro/zed/xiaomi-mimo), bulk imports, custom headers, provider
  nodes, combos, usage/quota/logs, translator, token-saver/RTK, CLI tools
  (28/28), media providers, MITM, PXPIPE, proxy pools (minus Netlify),
  skills, profile, endpoint/tunnel/Tailscale, MCP marketplace, in-app
  update (different but equivalent mechanism), password reset (CLI ops
  flow, parity via `openproxy auth reset-password`).
