# UI/UX Acceptance Criteria

How to verify each added/missing feature. General rule (AGENTS.md #7):
test behavior, not compilation — each criterion must be exercised against a
running dashboard (`./scripts/dev.sh` + `cd web && pnpm build`, then
`http://127.0.0.1:4623/dashboard/...`).

## F1 — Web-login (P0)

Backend contract (to be defined with the Rust module spec):

- `GET /api/providers/web-login` → `{ providers: [...], profiles: [...] }`
- `POST /api/providers/web-login` `{ provider, profile }` → starts session
- `GET /api/providers/web-login?provider=<id>` →
  `{ status: opening|waiting|success|error, profile, accountEmail?, error?, savedConnectionId? }
- Cancel endpoint per 9router `cancelWebLogin`.

UI acceptance:

1. On `/dashboard/providers/[id]` for a web provider (e.g. `grok-web`), a
   "Login via browser" button appears in the connections area; it does NOT
   appear for non-web providers.
2. Clicking opens a modal showing the three stages; profile dropdown lists
   server profiles + `default`, and the choice persists across reopen
   (localStorage `weblogin:profile:<provider>`).
3. After simulated/real login completion, status reaches `success`, a new
   connection row appears without manual credential entry, and
   `onConnected` refreshes the connection list.
4. Error path: session `status === "error"` shows the server error message;
   cancel stops polling and closes cleanly.
5. No cookie/token value ever reaches the client — only status fields
   (security criterion; verify in network tab).
6. Regression: existing OAuth/API-key/cookie add flows unchanged.

## F2 — Netlify deploy (P1)

1. `/dashboard/proxy-pools` shows four deploy options: Vercel, Cloudflare,
   Deno, Netlify.
2. Netlify deploy calls `POST /api/proxy-pools/netlify-deploy`, shows
   progress, and on success displays `deployUrl` (copyable) — same UX as
   the other three.
3. Failure shows `data.error || "Deploy failed"` toast.
4. `deploying` guard blocks concurrent deploys (existing `:351-371` checks).

## F3 — CommandCode auto-import (P1)

1. In AddApiKeyModal for `commandcode`, "Import from Command Code CLI"
   button is visible only for that provider.
2. With `~/.commandcode/auth.json` present: click → spinner → name/apiKey
   fields prefilled (`user_...` key); user can still edit before save.
3. Without credentials: inline error "Could not find Command Code
   credentials" / "Failed to auto-import…".
4. Saved connection authenticates against the commandcode executor
   (`src/core/executor/commandcode.rs`).

## F4 — TTS config completion (P1)

For each of `gemini`, `xiaomi-mimo`, `selfhosted-tts` on
`/dashboard/media-providers/tts/[id]`:

1. Example card renders provider-appropriate controls (not edge-tts
   defaults): gemini → language hint + per-model voices; xiaomi-mimo →
   style input + language dropdown (Chinese/English); selfhosted-tts →
   manual model + voice id fields.
2. TTS generation request succeeds end-to-end for at least gemini (backend
   `src/core/media/tts/gemini.rs` exists) — or document backend gap
   separately if it fails.
3. Regression: existing TTS providers (edge-tts, openai, elevenlabs, …)
   unchanged.

## F5 — Cloud-sync wiring (P2)

- Decision recorded in `docs/migration/decisions.md`; either
  `initializeCloudSync()` runs once per dashboard load (verify single
  invocation, no duplicate intervals) or dead files removed and no
  console errors.

## F6 — Catalog drift guard (P2)

- Script/CI check fails when Rust provider registry IDs and
  `providers.ts` keys diverge (or documents accepted deltas).

## F7 — ollama-local TTS fields (P2)

- If restored: example card offers WAV/PCM format selection and the
  generated audio format matches the request.

## Cross-cutting regression suite (run for ANY UI change)

- `cd web && pnpm build` succeeds; dashboard serves on :4623.
- Top-4 surfaces per `reference/openproxy/AGENTS.md`: providers page,
  cli-tools/opencode, combos page, `ModelSelectModal` — manual smoke each.
- Login → dashboard → provider add (API key) → combo create → usage page
  renders data.
- `cargo test -p openproxy --lib` unaffected (UI-only changes).
