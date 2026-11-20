# Known Deviations — 9Router (v0.5.119) vs OpenProxy (v0.3.0)

Catalog of confirmed and suspected behavioral differences. Each entry:
behavior → 9router evidence → openproxy evidence → classification →
impact → recommendation.

Classifications: `MISMATCH` (confirmed behavioral difference),
`INTENTIONAL_CHANGE` (deliberate, documented divergence),
`PARTIAL`, `UNKNOWN` (insufficient evidence — verify before acting).

Path prefixes: `9r:` = `reference/9router/`, `op:` = `reference/openproxy/`.

---

## A. Confirmed MISMATCH — 9router v0.5.116/v0.5.119 features absent

### D-01 — `synthetic` provider missing — MISMATCH

- **Behavior:** 9router v0.5.119 adds provider `syn`/`synthetic`:
  OpenAI-compatible upstream `api.synthetic.new`, always-on `hf:` model
  fallback, live model discovery, usage tracker reading `GET /v2/quotas`,
  key validation through `/v2/quotas` (the public `/openai/v1/models`
  answers 200 for any Bearer), Test button routed through `validateUrl`.
- **9r evidence:** `CHANGELOG.md:4` (feature), `:35` (validation fix);
  provider registry `open-sse/providers/registry/synthetic.js` (added in
  the v0.5.119 commit).
- **op evidence:** no `synthetic`/`syn` entry in
  `src/core/executor/default.rs` `PROVIDER_CONFIGS`; `synthetic` appears
  only as an alias-map row (`src/core/model/mod.rs:111`,
  `provider_catalog.json:92`) and unrelated "synthetic response" helpers
  (`default.rs:1779,1812,1850`). No `/v2/quotas` usage handler found.
- **Impact:** connections/models for `syn` cannot be created or routed;
  `/v1/models` catalog (v0.5.112 snapshot) lacks it.
- **Recommendation:** port on next catalog sync (v0.5.119+): provider
  config, model catalog, quota fetcher arm, validateUrl probe.

### D-02 — Claude Fable 5.2 / Fable 5.1 retirement — MISMATCH

- **Behavior:** 9router v0.5.119 adds `claude-fable-5-2` ($8/$40) as the
  Fable flagship and `claude-haiku-5-5`; retires Fable 5.1 from the claude,
  GitHub Copilot and OpenCode Zen **catalogs** while keeping
  capabilities/pricing rows so existing `claude-fable-5-1` configs still
  translate and bill.
- **9r evidence:** `CHANGELOG.md:5` (adds + CLI version), `:16` (retire
  note); catalog/capability files under `open-sse/providers/` and
  `config/`.
- **op evidence:** catalog has `claude-fable-5` and `claude-fable-5-1`
  (`provider_catalog.json:195,210,969,974,2040,2045,3013,6621,8844`) and
  `claude-haiku-5-5` is present, but **no `claude-fable-5-2` anywhere**
  (grep `fable-5-2`/`fable_5_2` → 0 hits in `src/`). Fable 5.1 remains in
  all catalogs (no retirement split implemented).
- **Impact:** new flagship model unresolvable; stale catalog advertises a
  retired model id (still functional upstream per 9router's own note, so
  impact is catalog accuracy + missing new model).
- **Recommendation:** catalog re-sync + verify the retire-vs-keep split is
  reflected (caps/pricing retained, catalog entries removed for
  claude/copilot/opencode-zen only).

### D-03 — Antigravity Gemini 4 Carbon tiers — MISMATCH

- **Behavior:** 9router v0.5.119 adds Gemini 4 Carbon in
  low/medium/high tiers plus a bare alias resolving to medium; tiers are
  tracked in the usage quota list. CommandCode also gains
  `google/gemini-4-carbon`.
- **9r evidence:** `CHANGELOG.md:6-7`.
- **op evidence:** `grep -ri carbon src/` → **0 hits**. Argon tiers exist
  (`gemini-4-argon-{low,medium,high}` in `provider_catalog.json`,
  `vertex.rs`, `capabilities.rs`) but no Carbon.
- **Impact:** new Antigravity/CommandCode models unresolvable; quota rows
  missing.
- **Recommendation:** port with the v0.5.119 catalog sync; add tier
  resolution + quota tracking entries.

### D-04 — `sensenova-intl` provider — MISMATCH

- **Behavior:** 9router v0.5.119 adds `sensenova-intl` on
  `token.sensenova.ai` for international keys (`.cn` host 401s them).
- **9r evidence:** `CHANGELOG.md:15`.
- **op evidence:** `default.rs:329-332` has only `"sensenova"` →
  `https://token.sensenova.cn/v1/chat/completions` (test at :4728-4732
  pins the `.cn` URL). No `sensenova-intl`/`senseNova-intl` anywhere.
- **Impact:** international SenseNova keys cannot be used.
- **Recommendation:** add provider config + catalog entry on sync.

### D-05 — `/v1/models` `thinking_levels` field — MISMATCH

- **Behavior:** 9router v0.5.119 publishes `thinking_levels` on each model
  in `/v1/models`; opencode settings derive effort variants from the same
  source.
- **9r evidence:** `CHANGELOG.md:10`;
  `src/app/api/v1/models/route.js:623`
  (`if (Array.isArray(thinkingLevels) …) model.thinking_levels = thinkingLevels;`).
- **op evidence:** `src/server/api/v1_models.rs` contains no `thinking`
  reference (grep → 0); thinking levels exist internally
  (`src/core/utils/thinking_suffix.rs`, `executor/codex.rs:592`,
  `executor/opencode.rs:759`) but are not exposed on the models response.
- **Impact:** clients (opencode settings UI, third-party tools) cannot
  discover per-model effort variants; settings derivation has no source.
- **Recommendation:** emit `thinking_levels` in `v1_models` responses,
  sourced from the same capability matrix used by `thinking_suffix.rs`.

### D-06 — Claude CLI version fingerprint — MISMATCH (needs owner decision)

- **Behavior:** 9router v0.5.119 auto-tracks the latest `@anthropic-ai/claude-code`
  npm version for the spoofed `claude-cli/<v>` User-Agent, floor `2.1.322`,
  pinnable via `CLAUDE_CLI_VERSION` env.
- **9r evidence:** `CHANGELOG.md:5`;
  `open-sse/providers/shared.js:26-29` (`CLAUDE_CLI_VERSION = "2.1.322"`,
  `setClaudeCliFallback`), `open-sse/utils/claudeCliVersion.js:7-23`
  (env pin + npm lookup), used by `shared.js:42`,
  `registry/claude.js:28`, `services/usage/claude.js:18`,
  `utils/proxyFetch.js:12`.
- **op evidence:** `src/core/executor/provider.rs:166-168` —
  `const CLAUDE_CLI_VERSION: &str = "2.1.280";` static pin, no env
  override, no npm tracking. Comment claims "a moving version would itself
  be a fingerprint" — a deliberate choice that is now **stale relative to
  the reference** (2.1.280 < floor 2.1.322).
- **Impact:** Anthropic may reject or deprioritize requests bearing an
  outdated CLI version (9router bumped the floor because the backend
  rejects old identities — cf. the Codex CLI 0.159.0→0.167.1 rejection at
  `CHANGELOG.md:24`). Every Claude OAuth request carries the stale UA.
- **Recommendation:** **owner decision.** Either (a) bump the pin to ≥
  2.1.322 and add a `CLAUDE_CLI_VERSION` env override (parity), or
  (b) keep static pinning as a deliberate fingerprint-stability choice
  and accept drift — document as INTENTIONAL_CHANGE. Do not leave it
  silently stale.

### D-07 — Bare `claude-*` → Claude OAuth fallback — MISMATCH

- **Behavior:** when a bare `claude-*` model id (no `provider/` prefix)
  infers provider `anthropic` (API key) but **no anthropic connection is
  active** and a Claude OAuth (`claude`) connection is, 9router reroutes
  to `claude` instead of failing "No active credentials".
- **9r evidence:** `src/sse/services/model.js:78` (call site),
  `:96-108` (`fallbackToClaudeOAuth` — checks `getProviderConnections`
  for `anthropic` then `claude`, returns `{provider:"claude"}`).
- **op evidence:** `src/core/model/mod.rs:482-483` —
  `infer_provider_from_model_name` returns `"anthropic"` for
  `claude-*` unconditionally; no equivalent connection-aware fallback
  found in `chat.rs`/`model/mod.rs` (grep `fallback.*claude`,
  `claude_oauth` → only refresh/executor internals).
- **Impact:** OAuth-only users sending bare `claude-sonnet-4-5` get a
  credentials error where 9router succeeds.
- **Recommendation:** port `fallbackToClaudeOAuth` into model resolution
  (it is async — needs the connection store; place it where provider
  resolution already has DB access, likely `chat.rs` dispatch).

### D-08 — Codex Image edits endpoint + model fallback — PARTIAL

- **Behavior:** 9router v0.5.119 sends GPT Image **edits** to the native
  `images/edits` endpoint and falls back to `gpt-5.6-terra` when the
  account rejects `gpt-6-sol` **before** the model locks.
- **9r evidence:** `CHANGELOG.md:22`; related v0.5.111/112 Codex Image
  work at `CHANGELOG.md:112` (`gpt-6-sol` drives `image_generation`,
  `cx/gpt-6-sol-image`, dropped `gpt-5.6-*-image` aliases).
- **op evidence:** `src/core/media/image/codex.rs:25` only defines the
  generations URL `…/backend-api/codex/images/generations`; :453 mentions
  "Responses SSE for edits and controls" (comment) — no `images/edits`
  route constant found; catalog still carries `gpt-image-2.5-*` and
  `gpt-image-2.6-*` (`provider_catalog.json`) but no `gpt-6-sol-image`
  alias handling verified.
- **Impact:** image edits may hit the wrong endpoint; rejected `gpt-6-sol`
  image requests may lock the model instead of falling back.
- **Recommendation:** verify edit-path URL construction and the
  pre-lock fallback; port if absent.

---

## B. INTENTIONAL_CHANGE — documented openproxy divergences (verified present)

Source: `op:docs/parity-9router.md:55-75`, `op:docs/residual-gaps.md:49-66`.
These are deliberate; migration work must not revert them.

| ID | Deviation | Evidence | Rationale |
|----|-----------|----------|-----------|
| D-20 | SSRF checks on image prefetch, fail closed | `parity-9router.md:59` | Security hardening vs 9router |
| D-21 | Fail-loud on missing credentials (no `Bearer undefined`) | `parity-9router.md:60` | Avoids silent bad-auth upstream calls |
| D-22 | Refresh dedup does not cache null failures | `src/oauth/token_refresh.rs:~269-281` (per doc) | 9router bug — failed refreshes were cached |
| D-23 | Combo quarantine (operator mute + auto-quarantine) | `src/core/combo/mod.rs`; `parity-9router.md:62` | Reliability (CLI hang fix) |
| D-24 | Encrypted SQLite secrets | `parity-9router.md:63` | Security; openproxy-only feature |
| D-25 | PXPIPE: `/api/pxpipe/*` endpoints exist but manage no install/lifecycle — "reports the library-mode skeleton state" | `src/server/api/pxpipe.rs:1-9` header comment; routes :30-36 | 9router manages an external npm compressor; openproxy exposes status/stats/logs only. PARTIAL port — compression itself not wired |
| D-26 | Hedging / Shadow / Auto-combo: scaffold modules only; chat maps unknown combo names to fallback | `src/core/combo/{hedging,shadow,auto_combo}.rs`; `parity-9router.md:65`; no `hedging`/`shadow`/`auto_combo` matches in `chat.rs` dispatch | Same effective chat surface as 9router (fallback/RR/fusion only) |
| D-27 | Simulation ("mock") engine behind non-default `simulation` cargo feature | `parity-9router.md:73`; `chat.rs:1859` comment | `/v1/models` advertises real catalog while simulator knows a stub list — kept off by default |
| D-28 | UI divergences: favourites star (keyboard-reachable, extra tab stop), multi-select footer/outline row, bulk-add gate for Azure/xAI/Ollama-local, provider-toggle rollback reporting, hint-bar text | `parity-9router.md:66-72`; `AddApiKeyModal.tsx:81`, `ProvidersPageClient.tsx:373-377` | OpenProxy UI is the product UI; several are deliberate fixes of 9router UX bugs |
| D-29 | Bare-name prefix routing mirrors `MODEL_PREFIX_PROVIDERS` exactly (incl. `jamba-*`/`mistral-*`/`command-*`/`grok-*` → openai fallback) | `src/core/model/mod.rs:455-499` (esp. :482-499 and the comment block) | Parity with 9router `open-sse/services/model.js:126-158`; documented at `parity-9router.md:74` |
| D-30 | Deprecated `qwen` provider kept routable → `alims-intl` transport; OAuth 400 naming `alims-intl` | `src/core/executor/default.rs:30-48` `DEPRECATED_PROVIDERS`; `parity-9router.md:75` | 9router removed `qwen` (`accf2c5`) but openproxy keeps stored connections/prefix working |
| D-31 | Embeddings combo rejection message wording differs | `parity-9router.md:68` | Cosmetic; same 400 shape |
| D-32 | Combo `Retry-After` sourced from member JSON body only (matches 9router; header effectively never emitted on combo failure) | `parity-9router.md:69` | Parity, verified |
| D-33 | API contract: OIDC `/api/auth/oidc/login` (was `/start`), `/api/shutdown`+`SHUTDOWN_SECRET`, LLM under `/v1/*` not `/api/v1/*`, password rotate vs reset, dashboard DB password re-auth | `docs/residual-gaps.md:63-66,168-169` | OpenProxy product contract, not a 9router clone |
| D-34 | Transport hardening: rustls offers X25519-first kx (covers 9router's `NINEROUTER_TLS_ECDH_CURVE` pin); happy-eyeballs racing connector and undici-8 socket fixes not ported | `docs/parity-9router.md:173-193` | reqwest/hyper has no RFC-8305 racing; deferred as JS-only. PARTIAL |
| D-35 | Vertex SA JWT mint in executor, not OAuth dispatch | `parity-9router.md:110,201` | Design split, not a gap |

---

## C. UNKNOWN — v0.5.116/v0.5.119 items not yet verified in openproxy

Each cites the 9router changelog line (the feature's source of truth) and
the openproxy search performed. **Do not treat as gaps or as parity until
verified.**

| ID | 9router change | 9r evidence | op check performed | Status |
|----|----------------|-------------|--------------------|--------|
| D-09 | ClinePass quota tracker mapping 5h/weekly/monthly plan windows | `CHANGELOG.md:8` | grep `clinepass` in `src/core/usage/`, `src/server/api/quota*` → no quota handler found; clinepass exists only in chat/oauth paths | UNKNOWN (likely missing) |
| D-10 | OpenCode: proxy-pool session cache keyed by proxy on wreq-js transport; free-lane "overloaded" 429 backoff; drop rejected session ids | `CHANGELOG.md:20` | `src/core/executor/opencode.rs` has session-id logic (:50-348) but no proxy-keyed cache or wreq transport found | UNKNOWN |
| D-11 | NVIDIA NIM: strip 400-ing params, `dropClientMetadata`, connect-timeout cap, current catalogue, 15m degraded-cluster cooldown; also v0.5.112 `reasoning`→`reasoning_content` alias normalize (`CHANGELOG.md:83`) | `CHANGELOG.md:27,83` | `default.rs:383-384` plain OpenAI config; `api_key.rs:308-309` auth header only; no NIM-specific param/cooldown code found | UNKNOWN (likely missing) |
| D-12 | Quota auto-ping: catch Claude reset missed between ticks, retry after failure cooldown | `CHANGELOG.md:32` | `src/server/api/quota_auto_ping.rs` + `quota_ping_schedule.rs` exist; missed-reset retry path not verified | UNKNOWN |
| D-13a | `tool_reference` rename when cloaking tools (tool search stays enabled) | `CHANGELOG.md:17` | `src/core/utils/tool_deduper.rs:203-256` cleans `tool_reference` blocks naming stripped tools (z.ai 400 fix) — the *rename-on-cloak* variant not verified | UNKNOWN |
| D-13b | Antigravity: drop `~optional` from tool schemas (400 Unknown name) | `CHANGELOG.md:31` | `grep optional src/core/executor/antigravity*` not performed exhaustively; 9router had a similar `optional` strip at v0.5.65 (`CHANGELOG.md:970`) | UNKNOWN |
| D-13c | Translator: always emit `tool_result.is_error` for the Zed Anthropic wire | `CHANGELOG.md:29` | `src/core/executor/zed.rs` exists; `is_error` grep in zed.rs empty — emission may live in shared translator; not verified | UNKNOWN |
| D-13d | Pricing: gemini-4 models at real rate $2/$10 across commandcode/antigravity/vertex ids | `CHANGELOG.md:18` | `src/core/usage/pricing.rs` is a user-managed table (get/patch/delete at `src/server/api/pricing.rs:33-34`); gemini-4 rows not found in `pricing.rs` (grep empty) — pricing may sync from catalog | UNKNOWN |
| D-13e | Muse Web: accept Cookie-Editor JSON exports for credentials | `CHANGELOG.md:25` | `muse-web` referenced in `src/server/api/media.rs` + catalog only; credential-import path not verified | UNKNOWN |
| D-13f | Fal: validate keys through model catalog | `CHANGELOG.md:26` | `provider_validate.rs` exists; fal-specific catalog validation not verified | UNKNOWN |
| D-13g | `/v1/models` → opencode settings derive effort variants from `thinking_levels` | `CHANGELOG.md:10` | depends on D-05 (field absent) — downstream also absent | MISMATCH (consequence of D-05) |
| D-13h | Compatibility: advertise zstd only when runtime can decode | `CHANGELOG.md:28` | `deepseek_web.rs:1020` and `grok_web.rs:577` send `Accept-Encoding: gzip, deflate, br, zstd` unconditionally; reqwest features (`Cargo.toml:21`) lack `zstd` (wreq at :25 has it) — if those paths use reqwest, zstd is advertised but undecodable | UNKNOWN (possible MISMATCH) |
| D-13i | STT multipart via FormData (undici serialization fix) | v0.5.116 fixes block | N/A in Rust — `reqwest` has `multipart` feature (`Cargo.toml:21`); stt handlers build multipart natively | VERIFIED-N/A |
| D-13j | MiniMax Code `mcode-lease` usage in Provider Limits/usage route + `authType` dispatch | `CHANGELOG.md:37` | `src/oauth/minimax_lease.rs` + lease connection creation in `oauth.rs:7532-7622` exist; usage/quota display path not verified (no `mcode`/`lease` hits in `src/core/usage/`) | UNKNOWN |
| D-13k | Xiaomi Token Plan catalog swap (`mimo-v2.6-pro/flash`, `mimo-v2.5-asr`, 3 TTS variants; retired ids removed) | `CHANGELOG.md:36` | `mimo-v2.6` present in `chat/mod.rs`, `capabilities.rs`, `capacity_adapter.rs`; full retired-id removal not verified | UNKNOWN (likely synced via catalog) |
| D-13l | Routing: bare `claude-*` → Claude OAuth — **promoted to D-07 (MISMATCH)** | `CHANGELOG.md` routing fix + `src/sse/services/model.js:96-108` | verified absent | MISMATCH |
| D-13m | Qoder: keep `enable:false` catalog entries + sync upstream display names; 10605 queue-capacity transient; Sonus/Cantus static config; `/api/v2/image/upload` attachments (v0.5.75 `CHANGELOG.md` qoder bullets) | multiple | `src/core/executor/qoder.rs` is large and current-looking; per-item parity not exhaustively verified | UNKNOWN |
| D-13n | Kiro: stop splicing unserved regions; `KIRO_INTEGRITY_GATE=off` env; `reasoning`→`reasoning_content` for NIM (v0.5.116 `CHANGELOG.md:83`) | `CHANGELOG.md` v0.5.116 fixes | kiro executor exists; region-splice and env-gate not verified | UNKNOWN |
| D-13o | v0.5.116 transport DPI work (happy-eyeballs, undici 8→reverted to 7.30.2, `engines.node>=20.18.1`) | `CHANGELOG.md:12` (v0.5.119 re-pin), v0.5.116 transport bullet | partially covered by D-34; undici/engines N/A to Rust | INTENTIONAL_CHANGE / N/A |
| D-13p | ~40 additional v0.5.59–v0.5.116 changelog bullets (new providers landed: bedrock, nous, muse, opencode-zen, qoder-cn, hermes profiles, runcrate, token-harbor, dahl/atria/agnes/bai, nace/drex, tinyfish, elevenlabs STT — all confirmed present by grep) plus per-fix translator/streaming/quota/UI items | `CHANGELOG.md` | provider-level presence confirmed; individual fix-level parity not exhaustively audited | PARTIAL — spot-verified only |

---

## D. Verified in-parity (sample — do not re-audit)

| Area | Evidence |
|------|----------|
| All 17 report-P0 providers in `PROVIDER_CONFIGS` | `default.rs:87,256-363` |
| `preserveCacheControl` provider-aware | `registry.rs:572,909` |
| selfhosted-stt/tts/embedding | `stt.rs`, `media/tts/mod.rs`, `media/embeddings/mod.rs` |
| windsurf/trae/zed/grok-cli executors | `executor/{windsurf,trae,zed,grok_cli}.rs` |
| MITM handlers + DNS + CA | `src/core/mitm/`, `src/core/dns/` |
| `/v1/systemone` | `api/mod.rs:210`, `media.rs:344` |
| Bedrock, web providers, codex transcribe, mcode-lease auth, tinyfish, elevenlabs | files listed in §3 of `9router-vs-openproxy.md` |
| Double-`[DONE]` guard in passthrough stream | `chat.rs:4549-4556` |
| Combo strategies fallback/RR/fusion (+sticky limit) | `src/core/combo/`; dispatch has no hedging/shadow/auto-combo (matches 9router effective surface) |
| Deprecated `qwen` → `alims-intl` alias | `default.rs:30-48` |

## E. Priority recommendation

1. **P0 — catalog/version sync:** re-run `openproxy sync 9router` against
   ≥ v0.5.119 and port D-01–D-05 (new provider, models, `thinking_levels`).
2. **P0 — D-06 owner decision:** Claude CLI version strategy.
3. **P1 — D-07:** bare-`claude-*` OAuth fallback (small, user-visible).
4. **P1 — D-08:** Codex Image edits/fallback verification.
5. **P2 — resolve UNKNOWN rows** D-09–D-13j against source; most are
   v0.5.119 polish items.
