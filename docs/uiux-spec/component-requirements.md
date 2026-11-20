# Component Requirements for Missing Features

UI components needed to deliver the gaps in `missing-features.md`. All new
components go under `reference/openproxy/web/src/` following the existing
Astro-page + React-island pattern (`client:only="react"` mounts inside
`DashboardLayout`). Reuse `shared/components` primitives (Modal, Button,
Card, Badge, Toggle, Select, Input, Tooltip, ConfirmModal via
`shared/components/index.ts`).

## F1 — Web-login (P0)

Port of `9router/src/app/(dashboard)/dashboard/providers/components/WebLoginButton.js`:

- `WebLoginButton.tsx` — props `{ providerId, onConnected, size }`.
  - `WEB_LOGIN_PROVIDERS` set: `grok-web`, `chatgpt-web`, `gemini-web`,
    `muse-web`, `deepseek-web`, `uc-web`.
  - Modal states: `idle | opening | waiting | success | error` with stage
    list (Opening browser → Waiting for login → Saving connection).
  - Profile picker: `GET /api/providers/web-login` → `profiles[]`, persisted
    per provider in `localStorage` key `weblogin:profile:<providerId>`.
  - Poll `GET /api/providers/web-login?provider=<id>` until
    `status === "success"` (auto-creates connection server-side) or
    `"error"`; show `accountEmail`/preview on success; call `onConnected`.
  - Cancel → `POST`-equivalent cancel action (9router exposes
    `cancelWebLogin` server-side; UI needs the matching endpoint).
- Mount points: `components/providers/ConnectionsCard.tsx` (per web-provider
  connection row) and `components/providers/ProviderDetailPageClient.tsx`
  (alongside Add/OAuth buttons). Gate on provider ∈ WEB_LOGIN_PROVIDERS.
- Backend dependency: Rust `GET/POST /api/providers/web-login` +
  `?provider=` status + cancel, plus a headed-browser capture service —
  the heavy lift; UI can be built against a stubbed contract first.

## F2 — Netlify deploy (P1)

- No new component needed: extend the existing deploy modal pattern in
  `components/ProxyPoolsPageClient.tsx` (~line 813 "Deploy Vercel Relay"
  modal) with a fourth `handleNetlifyDeploy` + `POST
  /api/proxy-pools/netlify-deploy`. Mirror `handleDenoDeploy` (:425-446).

## F3 — CommandCode auto-import (P1)

- Extend `components/providers/AddApiKeyModal.tsx`: when
  `provider === "commandcode"`, show "Import from Command Code CLI" button
  (detecting spinner + error text, 9router `AddApiKeyModal.js:60-80`
  pattern) calling `GET /api/oauth/commandcode/auto-import`; prefill
  `name`/`apiKey` from `{found, apiKey, userName, keyName}`.

## F4 — TTS config completion (P1)

- Config-only: add `selfhosted-tts`, `gemini`, `xiaomi-mimo` entries to
  `shared/constants/ttsProviders.ts` copying semantics from
  `9router/src/shared/constants/ttsProviders.js:51-72,150-170`:
  - `selfhosted-tts`: `voiceSource: "manual"`, `hasModelSelector`,
    `hasVoiceIdInput`.
  - `gemini`: `hasLanguageHint`, `hasModelSelector`,
    `modelKey: "gemini-tts-models"`, `voiceKey: "gemini-tts-voices"`,
    `voicesPerModel: true`.
  - `xiaomi-mimo`: `hasStyleInput`, `hasLanguageHint`,
    `languageOptions: ["Chinese","English"]`,
    `modelKey: "xiaomi-mimo-tts-models"`, `voicesPerModel: true`.
- Verify `TtsExampleCard.tsx` renders `hasLanguageHint`, `hasStyleInput`,
  `languageOptions`, `voiceSource:"manual"` branches (it already consumes
  these config keys for other providers — check before assuming new props
  are needed; if missing, port the corresponding UI blocks from
  `9router/.../TtsExampleCard.js`).

## F5 — Cloud-sync client wiring decision (P2)

- Either import `initializeCloudSync()` inside
  `shared/services/initializeApp.ts` `runClientStartup()` (alongside
  `startQuotaAutoPingClient`), or delete `initializeCloudSync.ts` +
  `cloudSyncScheduler.ts` + unused `NineRemoteButton.tsx` export. Decision
  depends on the cloud-sync behavioral spec — do not wire blindly.

## F6 — Provider catalog drift guard (P2)

- No new UI component. Options: a `scripts/` check comparing Rust provider
  registry IDs vs `shared/constants/providers.ts` keys, or generate the TS
  file from a shared manifest. Prevents silent UI-metadata drift.

## Shared-component notes

- All new modals should use `shared/components/Modal.tsx` +
  `useNotificationStore` (`store/notificationStore.ts`) for toasts,
  `useCopyToClipboard` hook, and i18n via `shared/i18n` runtime if strings
  are user-facing.
- Follow AGENTS.md core surfaces: any model-list logic must stay consistent
  with `ModelSelectModal.tsx` and the provider page's Available Models.
