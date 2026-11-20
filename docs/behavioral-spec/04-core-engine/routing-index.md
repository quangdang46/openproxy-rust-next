# 04 — Core Engine (Part B): Routing, Fallback, Retry, Rate Limits, Quota

Scope: how 9Router resolves a client `model` string into a provider+model, how it
selects provider accounts ("connections"), how it falls back across models and
accounts, how it retries failed upstream calls, and how it tracks rate-limit
locks, quotas and token/cost usage.

Reference: 9Router pinned commit `1855aa44473e88feac9d3f131b9c0c5fc9706b68`
(`reference/9router`). All `open-sse/...` and `src/...` paths below are relative
to that repo root. OpenProxy comparison targets `reference/openproxy` pinned
commit `0cc228248090350a37ebafbd33d25b46e9590bd9` (Rust port under `src/`).

Part A (format translation / streaming / tool calling) is indexed in
[README.md](README.md). This index covers Part B files only.

## Files

| File | Contents |
|------|----------|
| [model-resolution.md](model-resolution.md) | `provider/model` parsing, provider alias map, model aliases (DB + built-in), provider-prefix inference, provider-node prefixes, upstream model id / thinking suffix, combo detection, Claude OAuth fallback. |
| [routing.md](routing.md) | End-to-end request orchestration: `handleChat` entry, key access, bypass, combo vs single-model dispatch, capacity adapter, `handleChatCore` transport/format selection, executor dispatch, 401/403 refresh-retry, error results. |
| [account-selection.md](account-selection.md) | `getProviderCredentials`: mutex, free providers, connection filtering (model locks, enabledModels, Antigravity quota), strategy selection (fill-first / round-robin / pinned), proxy resolution, credential shape. |
| [fallback.md](fallback.md) | Combo fallback loop (`handleComboChat`), strategies (fallback / round-robin / smart / fusion), capability reorder + auto-switch, empty-content failover, request-scoped 4xx advancement, account fallback loop in `handleSingleModelChat`, fusion fan-out/judge. |
| [retry.md](retry.md) | Executor-level retries (`BaseExecutor.execute`, `DEFAULT_RETRY_CONFIG`, per-URL attempts, fresh-socket replay), token-refresh retry (401/403 → `refreshWithRetry` ×3), transient-error waits, stream stall/first-chunk timeouts. |
| [rate-limits.md](rate-limits.md) | `modelLock_*` fields, `rateLimitedUntil` legacy field, `checkFallbackError` rule engine (`ERROR_RULES`), exponential backoff, transient/request-scoped classification, provider-reported `resetsAt`, GitHub monthly lock, success clearing. |
| [quota-usage.md](quota-usage.md) | Usage extraction/normalization/canonicalization per wire format, token estimation, `saveRequestUsage` persistence (usageHistory/usageDaily/_meta), cost calculation via pricing chain, pending-request tracking, provider quota fetchers (`getUsageForProvider`), Antigravity quota cache. |

## Status summary

| Area | Status |
|------|--------|
| Model string parsing & provider alias resolution | VERIFIED |
| DB model aliases & builtin alias | VERIFIED |
| Provider-prefix inference for bare model ids | VERIFIED |
| Provider-node prefix routing | VERIFIED |
| Upstream model id / thinking-suffix resolution | VERIFIED |
| Combo detection & dispatch | VERIFIED |
| Account selection (fill-first / round-robin / pinned) | VERIFIED |
| Model-lock + cooldown persistence | VERIFIED |
| `checkFallbackError` rule engine | VERIFIED |
| Combo fallback loop & empty-content failover | VERIFIED |
| Smart router & session stickiness | VERIFIED |
| Fusion combo (panel + judge) | VERIFIED |
| Executor retry config & token-refresh retry | VERIFIED |
| Usage extraction & canonicalization | VERIFIED |
| Usage/cost persistence (SQLite) | VERIFIED |
| Provider quota fetchers (per-provider `usage/*.js`) | PARTIAL (dispatch table verified; individual provider payloads not exhaustively traced) |

## Key architectural facts (verified)

1. **Two-level fallback**: a request first resolves to a *model candidate list*
   (single model or combo expansion incl. capacity-adapter augmentation), then
   `handleComboChat` iterates candidates; each candidate internally loops over
   *accounts* via `getProviderCredentials` + `markAccountUnavailable`
   (`src/sse/handlers/chat.js:274-389`).
2. **Model locks are flat DB fields** `modelLock_<model>` /
   `modelLock___all` on the `providerConnections` row — not a separate table
   (`open-sse/services/accountFallback.js:131-186`,
   `src/sse/services/auth.js:247-295`).
3. **Error classification is a single ordered rule list** (`ERROR_RULES`,
   `open-sse/config/errorConfig.js:59-85`) evaluated top-to-bottom: provider-
   scoped text rules → generic text rules → status rules; unmatched 4xx (except
   401/402/403/429) are *request-scoped* (no credential cooldown); everything
   else falls back with a 30 s transient cooldown.
4. **2xx is not success for combos**: streaming candidates are peeked for real
   content (`peekStreamForContent`, 45 s deadline) and empty generations fall
   through unless the finish reason is a no-retry class or it is the last
   candidate (`open-sse/services/combo.js:471-549`,
   `open-sse/services/emptyFailover.js:142-197`).
5. **Usage is canonicalized to one convention** before storage:
   `prompt_tokens` is cache-inclusive, `cached_tokens` and
   `cache_creation_input_tokens` are subsets (`canonicalizeUsage`,
   `open-sse/utils/usageTracking.js:164-210`); cost math assumes that
   convention (`open-sse/providers/pricing.js:475-506`).
6. **All routing state is in-process + SQLite**: rotation maps, sticky sessions,
   quarantine are `Map`s in module scope; locks/usage/pricing live in the
   `src/lib/db` SQLite layer (`~/.9router` or `DATA_DIR`).

## OpenProxy (Rust) comparison summary

OpenProxy already ports most of this surface:

- Model resolution: `src/core/model/mod.rs` — static
  `ALIAS_TO_PROVIDER_ID` map (~250 entries, lines 10-~250), `parse_model`
  (278), `resolve_model_alias_from_map` (329), `get_model_info` (351);
  `src/core/model/catalog*.rs` for model catalogs.
- Combo/fallback: `src/core/combo/mod.rs` (`check_fallback_error` :714,
  `get_rotated_models` :762, `get_combo_models_from_data` :893,
  `execute_combo_strategy` :975, member quarantine :833-861) plus
  `src/core/combo/{capacity_adapter,empty_failover,fusion,smart,ordering,
  auto_combo,hedging,shadow}.rs`.
- Account fallback: `src/core/account_fallback/mod.rs` (1431 lines —
  `AccountRegistry`, model locks :561-830, strategies :428+, health scoring).
- Usage/quota: `src/core/usage/{tracker,pricing,quota_fetcher,request_logger,
  antigravity_quota,grok_cli_quota_frame}.rs`,
  `src/db/sqlite/repo/usage_repo.rs`.
- `src/core/config/{error_config,runtime_config}.rs` mirror the JS config
  constants; `src/core/circuit_breaker.rs` is an addition with no direct JS
  counterpart found in this scope.

Structural note: OpenProxy's `combo/mod.rs` already carries 9router-parity
comments citing `combo.js` line numbers — treat it as a strong prior
implementation, but each entry below still lists what must be re-verified.

## Verification legend

`VERIFIED` = read in pinned source and cross-checked against tests/docs.
`PARTIAL` = core behavior read; edge branches not exhaustively traced.
`UNKNOWN` = not verified in source.

## Unresolved questions (global)

- Q1: Exact per-provider quota fetcher payloads (`open-sse/services/usage/*.js`,
  ~25 files) are inventoried by dispatch table only; individual response
  parsing is out of scope here.
- Q2: `open-sse/services/usage/synthetic.js` and lease-based providers
  (`minimaxCodeLease.js`, `minimaxCodeUsage.js`) have custom quota paths not
  fully traced.
- Q3: `src/sse/services/keyAccess.js` (per-API-key model/combo allowlists)
  gates routing before combos expand; documented here only at call sites —
  full behavior belongs to the auth/API-key spec area.
- Q4: OpenProxy divergence audit vs these specs is structural only; parity
  claims need per-entry verification during migration PRs.