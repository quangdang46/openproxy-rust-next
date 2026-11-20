# 9Router vs OpenProxy — Systematic Backend Comparison

> Behavioral difference audit between the two pinned reference trees.
> Companion catalog: [`known-deviations.md`](known-deviations.md).
> Index: [`README.md`](README.md).

## 1. Methodology

1. Read `reference/openproxy/parity-report.md` in full. It is a **summary**
   (97 lines) pointing to `docs/parity-9router-FULL.md` (4,352 lines, 122
   implementation specs) and `docs/parity-9router-impl.md` (1,849 lines).
   The report's audit is dated 2026-08-12 and compares 9router **v0.5.50**
   against an older openproxy claiming "v0.5.30 parity".
2. Extracted the full spec index (sections A–H, ~122 specs) from
   `parity-9router-FULL.md`.
3. Spot-verified P0 claims against the **pinned** trees — provider configs,
   executors, media handlers, MITM, translators, OAuth — rather than
   trusting the report's stale line numbers.
4. Read openproxy's own later parity docs (`docs/parity-9router.md`,
   `docs/residual-gaps.md`) which track fixes through 9router **v0.5.55**
   and list intentional divergences.
5. Computed the remaining version window from `reference/9router/
   CHANGELOG.md` (v0.5.112 snapshot → v0.5.119 pinned) and verified a
   sample of those changes directly in both trees.
6. Swept for differences the report never covered: catalog freshness,
   `/v1/models` response shape, CLI-version fingerprinting, bare-model
   routing fallbacks, and OpenProxy-only API surface.

## 2. Version alignment

| Artifact | Version | Evidence |
|----------|---------|----------|
| 9router pinned commit | v0.5.119 (2026-11-11) | `reference/9router/CHANGELOG.md:1`; commit `1855aa4` message "# v0.5.119". Note `package.json` still says `0.5.116` — version skew inside the reference itself |
| openproxy pinned commit | crate v0.3.0 (2026-11-10) | `reference/openproxy/Cargo.toml`; commit `0cc2282` "chore(beads): close all parity epics — sync complete" |
| openproxy embedded 9router catalog | **v0.5.112** snapshot | `src/core/model/sources/9router.json` header: `"ref": "v0.5.112"`, `"generatedAt": "2026-11-10T14:05:10.046Z"` |

**Consequence:** the parity-report's findings are almost entirely closed.
The live difference surface is (a) the v0.5.116/v0.5.119 changelog delta
and (b) openproxy's documented intentional deviations.

## 3. Status of parity-report.md findings (spot-verified)

The report claimed 78 P0 / 39 P1 / 5 P2 specs. Sampled across its priority
areas — **translation, SSE, OAuth, routing, fallback, media, executors** —
the pinned openproxy has since implemented the great majority:

### Providers (report section A — "17 providers missing → HTTP 500")

All now present in `reference/openproxy/src/core/executor/default.rs`
`PROVIDER_CONFIGS`:

- `alims-intl` (:256), `api-airforce` (:87), `baidu` (:272–273),
  `bluesminds` (:276–277), `clinepass` (:280), `codebuddy-intl` (:286),
  `featherless` (:296–297), `kilo-gateway` (:300), `perplexity-agent`
  (:304), `poolside` (:309–310), `tencent` (:313–314), `tokenrouter`
  (:317–318), `venice` (:358–360), `zed` (:363).
- The dead `PROVIDER_REGISTRY` in `provider.rs` still exists for media
  lookups, but live chat config lives in `default.rs` — the report's
  "dead code" concern is resolved by usage, not removal.
- Deprecated `qwen` is deliberately kept routable → `alims-intl`
  (`default.rs:30–48` `DEPRECATED_PROVIDERS`), an INTENTIONAL_CHANGE
  documented in `docs/parity-9router.md:75`.

### Executors (report section B)

- `grok-web` / `perplexity-web`: real executors now —
  `src/core/executor/grok_web.rs` (+ `grok_tls.rs` wreq Chrome146/macOS
  impersonation), `perplexity_web` handled in the same module area;
  NDJSON→SSE conversion and error mapping landed per
  `docs/parity-9router.md:19`.
- `windsurf` → `src/core/executor/windsurf.rs`; `trae` → `trae.rs`;
  `zed` → `zed.rs` (all present in `executor/mod.rs` dispatch).
- `grok-cli` → `grok_cli.rs` (the report's P0 executor gap; fixed per
  `docs/parity-9router.md:74`).
- `kimchi`, `kiro`, `iflow`, `azure`, `ollama-local`, `mimo-free`, `qoder`
  details from the report are covered by the parity fix list
  (`docs/parity-9router.md:8–39`) and dedicated executor files.

### OAuth / refresh

- Per-provider `dispatch_oauth_refresh`, Codex 8-day max refresh age,
  Kiro `external_idp` (Microsoft Entra form POST), xAI client_id fix —
  all listed as fixed in `docs/parity-9router.md:12,30,34` and
  `docs/residual-gaps.md:122–124`.
- Qwen OAuth deliberately removed (upstream dropped it); openproxy returns
  a 400 naming `alims-intl` — INTENTIONAL_CHANGE
  (`docs/parity-9router.md:110`).

### Media (report section E — 29 specs)

- `selfhosted-stt` / `selfhosted-tts` / `selfhosted-embedding` handlers
  exist (`src/server/api/stt.rs`, `src/core/media/tts/mod.rs`,
  `src/core/media/embeddings/mod.rs`) with catalog entries — the
  api.openai.com fallback risk is closed.
- Codex OAuth transcription (`cx/transcribe`, 9router v0.5.109):
  `src/server/api/stt.rs:65,154`.
- `xiaomi-mimo` TTS, `vercel-ai-gateway` embeddings/image, xAI image
  adapter, search failover breadth: covered per
  `docs/parity-9router.md:33` and media modules; remaining breadth items
  were tracked as open beads, most since closed.

### Translators / pipeline

- `preserveCacheControl` is now provider-aware:
  `src/core/translator/registry.rs:572` passes
  `provider_preserves_cache_control(provider)` into
  `filter_to_openai_format` (:909) — the report's "hardcoded false" P0 is
  fixed.
- Kiro `is_error`/`max_thinking_length`/`inferenceConfig`,
  `reasoning_effort→reasoning`, `reasoning_details[]`, Antigravity
  envelope, `client_metadata` strip: addressed per the fix list and
  translator modules under `src/core/translator/`.
- Pipeline order documented and implemented
  (`docs/parity-9router.md:77–91`): detect format → targetFormat →
  transport → stream plan → providerThinking → strip/modality →
  translate → RTK → Headroom → Caveman/Ponytail → tool dedupe → executor
  → 401/429 → selective lock.

### Combo / fallback / SSE

- Combo strategies: fallback, round-robin+sticky (`select_with_sticky_limit`),
  fusion — `src/core/combo/`; hedging/shadow/auto-combo remain scaffolds
  that the chat dispatcher maps to fallback, matching 9router's effective
  chat surface (INTENTIONAL_CHANGE, `docs/parity-9router.md:65`).
- Double-`[DONE]` guard exists in the stream path
  (`src/server/api/chat.rs:4549–4556` explicitly prevents emitting two
  `[DONE]` sentinels) — relevant to 9router v0.5.119's "single framed
  [DONE]" fix; openproxy already handles it (VERIFIED for the passthrough
  case inspected).
- `web_fetch` selective model-lock clear landed
  (`docs/residual-gaps.md:77`).

### Features the report flagged (v0.5.35–50 window)

Capacity adapter (`src/core/combo/capacity_adapter.rs`), client detection,
`X-9Router-Token-Saver` header, GitHub monthly reset, forceStream token
folding, adaptive thinking, RTK git-log filter, caveman directives,
headroom formats — all listed as fixed in
`docs/parity-9router.md:8–39` and `docs/residual-gaps.md:70–88`.
PXPIPE is the exception: API skeleton only (see deviations D-25).

## 4. Confirmed current differences — v0.5.116/v0.5.119 delta

These post-date openproxy's v0.5.112 catalog sync. Full evidence in
`known-deviations.md`.

| ID | Difference | Class |
|----|-----------|-------|
| D-01 | `synthetic` provider absent (api.synthetic.new, `/v2/quotas`, validateUrl catalog check) | MISMATCH |
| D-02 | `claude-fable-5-2` absent; Fable 5.1 not retired from claude/copilot/opencode-zen catalogs | MISMATCH |
| D-03 | Antigravity Gemini 4 Carbon low/medium/high tiers + bare→medium alias absent | MISMATCH |
| D-04 | `sensenova-intl` provider absent (only `sensenova` `.cn` host) | MISMATCH |
| D-05 | `/v1/models` does not emit `thinking_levels` | MISMATCH |
| D-06 | `CLAUDE_CLI_VERSION` pinned `2.1.280`, no npm auto-track / env override (9router floor now 2.1.322) | MISMATCH |
| D-07 | No bare-`claude-*` → Claude OAuth fallback (`fallbackToClaudeOAuth`) | MISMATCH |
| D-08 | Codex Image edits/`gpt-5.6-terra` fallback — partial | PARTIAL |
| D-09–D-13 | ClinePass quota tracker, OpenCode proxy-pool session cache, NVIDIA NIM cooldown/param-strip, quota auto-ping missed-reset retry, misc translator/streaming/quota details | UNKNOWN |

## 5. Documented intentional deviations (do not "fix")

From `reference/openproxy/docs/parity-9router.md:55–75` plus
`docs/residual-gaps.md:49–66` — all verified present in the pinned tree:

- Security hardening: SSRF on image prefetch, encrypted SQLite secrets,
  shutdown secret, dashboard password re-auth, API contract changes
  (OIDC path rename, `/v1/*` LLM mount, password rotate).
- Reliability fixes over 9router bugs: refresh dedup without null caching,
  combo quarantine, provider-toggle rollback reporting, bulk-add gate for
  Azure/xAI/Ollama, video re-bill guard.
- Product/UI differences: favourites star, ModelSelectModal extras,
  PXPIPE skeleton, hedging/shadow/auto-combo scaffolds, simulation engine
  behind a non-default cargo feature, deprecated `qwen` kept routable,
  bare-name prefix routing parity note.
- Transport: rustls X25519-first covers 9router's TLS-curve pin;
  happy-eyeballs racing connector not ported (documented decision).

Full table with evidence: `known-deviations.md` §B.

## 6. OpenProxy-only surface (extra, not a gap)

`src/server/api/` exposes routes with no 9router counterpart: `a2a.rs`,
`admin_items.rs`, `budget_guard.rs`, `catalog_sync.rs`,
`cloud_credentials.rs`, `cloud_sync.rs`, `db_backups.rs`, `mcp_server.rs`,
`mitm_config.rs`, `observability.rs`, `pricing.rs`,
`provider_filters.rs`, `provider_overrides.rs`, `quota_ping_schedule.rs`,
`sanitization.rs`, `settings_payload_rules.rs`, `shutdown.rs`, `tags.rs`,
`translator.rs`, plus `/v1/models` extensions (`v1_models.rs`). Relevant
when scoping "full parity" — parity is about 9router behavior, not API
surface equality.

## 7. Residual UNKNOWNs / recommended next audit steps

1. Re-sync or hand-port the v0.5.116→v0.5.119 changelog delta (the
   confirmed MISMATCH rows are the tip; ~60 bullets total, most are
   dashboard/UI or provider-catalog data).
2. For each `UNKNOWN` row in `known-deviations.md`, verify against source
   before scheduling work.
3. Decide whether openproxy's static `CLAUDE_CLI_VERSION` pin is an
   acceptable fingerprint strategy or should track npm like 9router
   (owner decision — security/fingerprint trade-off).
4. `parity-report.md` should be treated as superseded; consider adding a
   header noting it describes the v0.5.50→v0.5.30 window only.
