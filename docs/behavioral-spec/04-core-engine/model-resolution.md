# Model Resolution

How a client-supplied `model` string becomes `{ provider, model }`, including
provider aliases, DB model aliases, combos, provider-node prefixes, and the
upstream model id sent to the provider.

Reference: 9Router @ `1855aa4`. Paths relative to `reference/9router`.
OpenProxy comparison: `reference/openproxy` @ `0cc2282`, mainly
`src/core/model/mod.rs`.

---

### ME-01 — `provider/model` vs bare-alias parsing (`parseModel`)

- **Description**: Splits the model string on the FIRST `/`. If a slash exists,
  the prefix is treated as provider-or-alias and resolved through the provider
  alias map; the remainder is the model id. Without a slash, the whole string is
  treated as an alias/model-id candidate (`isAlias: true`).
- **Source**: `open-sse/services/model.js`, `parseModel`, lines 34-55;
  `resolveProviderAlias`, lines 27-29.
- **Trigger**: Every chat request (`src/sse/handlers/chat.js:194` via
  `getModelInfo`) and other modality handlers.
- **Inputs**: `modelStr` string (after `[1m]`-style context-marker stripping at
  `chat.js:58` via `stripModelContextMarker`).
- **Processing**: `modelStr.indexOf("/")` — first slash only, so
  `a/b/c` → provider `a`, model `b/c`. Empty input → all-null result.
- **Outputs**: `{ provider, model, isAlias, providerAlias }`.
- **Side effects**: none (pure).
- **Dependencies**: `ALIAS_TO_PROVIDER_ID` built at module load from
  `MEDIA_ONLY_ALIASES` (lines 5-11) + every registry entry's `id`, `alias`,
  `aliases[]` (lines 13-18).
- **Error cases**: falsy input → `{provider:null, model:null, isAlias:false}`.
- **Edge cases**: leading `/` → empty provider alias; model containing further
  slashes preserved in `model`.
- **Test evidence**: `tests/unit/model-routing.test.js`,
  `tests/unit/model-name-regex.test.js`, `tests/unit/v1-model-lookup-3588.test.js`.
- **OpenProxy comparison**: `src/core/model/mod.rs` `parse_model` (line 278)
  and `ParsedModel` (line 250); alias table is a hand-maintained
  `ALIAS_TO_PROVIDER_ID` `Lazy<HashMap>` (lines 10-~250) instead of being
  generated from a registry — drift risk if 9router adds aliases.
- **Rust migration requirements**: replicate first-slash split and
  alias→id resolution; generate or sync the alias table from the same source
  as 9router's registry; preserve `providerAlias` (pre-resolution prefix) for
  provider-node matching.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### ME-02 — Provider alias map construction

- **Description**: `ALIAS_TO_PROVIDER_ID` maps every known provider alias to its
  canonical registry `id`. Built once at import: media-only providers without a
  transport registry entry keep explicit entries (`el`→`elevenlabs`,
  `jina`→`jina-ai`, `polly`→`aws-polly`); then each `REGISTRY` entry contributes
  `id→id`, `alias→id`, and each `aliases[]→id`.
- **Source**: `open-sse/services/model.js`, lines 5-18.
- **Trigger**: module load of `open-sse/services/model.js` (imported by
  `open-sse/index.js` and `src/sse/services/model.js`).
- **Inputs**: `REGISTRY` from `open-sse/providers/registry/index.js`.
- **Processing**: object spread/assignment; later entries can overwrite earlier
  keys if aliases collide (insertion order = registry order).
- **Outputs**: static lookup used by `resolveProviderAlias`.
- **Side effects**: module-level constant.
- **Dependencies**: `open-sse/providers/registry/index.js` (auto-generated
  import list), `open-sse/providers/index.js` PROVIDER_MODELS.
- **Error cases**: unknown alias passes through unchanged
  (`ALIAS_TO_PROVIDER_ID[x] || x`, line 28) — an unrecognized prefix becomes the
  provider id verbatim.
- **Edge cases**: registry `alias` equal to `id` still maps; `aliases[]` arrays.
- **Test evidence**: `tests/__baseline__/verify-*.mjs` compare providers/aliases
  snapshots (per repo CLAUDE.md); `tests/unit/provider-quota-visibility.test.js`,
  `tests/unit/model-catalog-scope.test.js`.
- **OpenProxy comparison**: static map in `src/core/model/mod.rs:10-250`;
  comments cite 9router registry files per entry. OpenProxy includes many
  aliases (cn/intl/web providers) — verify 1:1 coverage vs pinned registry.
- **Rust migration requirements**: single source of truth for alias→id;
  unknown prefixes must pass through (they may be provider-node prefixes or
  `openai-compatible-*`/`anthropic-compatible-*` dynamic providers).
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether any alias collisions exist in the pinned
  registry (later-wins semantics) — not exhaustively diffed.

### ME-03 — App-side model resolution with local overrides and provider nodes

- **Description**: `src/sse/services/model.js` wraps the core resolver:
  (a) `LOCAL_PROVIDER_ALIASES` (`xmtp`→`xiaomi-tokenplan`) applied to the
  parsed prefix; (b) for `provider/model` strings whose prefix is NOT a
  reserved provider id/alias, the prefix is matched against user-defined
  provider *nodes* (`openai-compatible`, `anthropic-compatible`,
  `custom-embedding`) by `node.prefix`, returning `{provider: node.id}`;
  (c) bare names first check the `combos` table — a combo name returns
  `{provider:null}` to signal combo handling; (d) otherwise delegates to
  `getModelInfoCore` and post-processes with `fallbackToClaudeOAuth`.
- **Source**: `src/sse/services/model.js` — `LOCAL_PROVIDER_ALIASES` 7-10,
  `RESERVED_PROVIDER_PREFIXES` 12-17, `parseModel` 19-25, `getModelInfo`
  38-79 (node matching 44-62, combo check 71-76), `getComboModels` 85-94,
  `fallbackToClaudeOAuth` 100-107.
- **Trigger**: `handleSingleModelChat` (`src/sse/handlers/chat.js:194`) and
  smart-router (`src/sse/services/systemoneRouter.js:52`).
- **Inputs**: model string; DB state (`getProviderNodes`, `getComboByName`,
  `getModelAliases`, `getProviderConnections`).
- **Processing**: ordered checks exactly as listed; reserved prefixes are all
  registry ids + aliases + local aliases, so node prefixes can never shadow a
  built-in provider.
- **Outputs**: `{ provider, model }` or `{ provider: null, model }` for combos.
- **Side effects**: DB reads only.
- **Dependencies**: `@/lib/localDb` (`getModelAliases`, `getComboByName`,
  `getProviderNodes`, `getProviderConnections`), `open-sse/services/model.js`.
- **Error cases**: unknown bare name → `getModelInfoCore` alias/inference
  fallback (ME-04/ME-05); DB errors propagate (no catch).
- **Edge cases**: `providerAlias` preserved from core parse even when provider
  was resolved through alias map — node matching uses the raw prefix.
- **Test evidence**: `tests/unit/model-routing.test.js`,
  `tests/unit/v1-models-combo-context.test.js`,
  `tests/unit/provider-custom-models.test.js`,
  `tests/unit/model-test-routing.test.js`.
- **OpenProxy comparison**: `get_model_info(model_str, db)` in
  `src/core/model/mod.rs:351` — verify it performs the same ordering
  (local alias → node prefix → combo → alias map → prefix inference →
  claude-OAuth fallback).
- **Rust migration requirements**: async DB lookups inside resolution;
  preserve `{provider:null}` combo sentinel; keep reserved-prefix guard.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether OpenProxy implements provider-node prefix
  matching and the `fallbackToClaudeOAuth` rewrite — needs targeted check.

### ME-04 — DB model aliases (`modelAliases` kv + builtin)

- **Description**: Bare model names (no `/`) are looked up as aliases in the
  `modelAliases` KV scope (user-defined `alias → "provider/model"` or
  `{provider, model}`), then in `BUILTIN_MODEL_ALIASES`
  (`grok-build` → `gcli/grok-build`). Alias values may be a string
  `"provider/model"` or an object `{provider, model}`.
- **Source**: `open-sse/services/model.js` — `BUILTIN_MODEL_ALIASES` 20-22,
  `resolveModelAliasFromMap` 61-87, `getModelInfoCore` 94-123;
  `src/lib/db/repos/aliasRepo.js` `getModelAliases`/`setModelAlias`/
  `deleteModelAlias` (kv scope `modelAliases`); `src/sse/services/model.js:30-33,78`.
- **Trigger**: bare (slashless) model strings reaching `getModelInfo`.
- **Inputs**: alias string; aliases map (async getter `getModelAliases`).
- **Processing**: `aliases[alias]` → if string containing `/`, split on first
  slash and resolve provider alias; if object with `provider`+`model`, resolve
  provider alias on `provider`. Builtin map checked second.
- **Outputs**: `{ provider, model }` or null → falls through to prefix
  inference.
- **Side effects**: none.
- **Dependencies**: `aliasRepo` KV storage; `resolveProviderAlias`.
- **Error cases**: malformed alias value (non-string/non-object) → null →
  inference fallback.
- **Edge cases**: alias value `"provider/model/extra"` → model keeps slashes;
  alias pointing to another alias is NOT recursively resolved (single hop).
- **Test evidence**: `tests/unit/model-routing.test.js`,
  `tests/unit/alias-*` (search `tests/unit` for alias tests),
  `tests/unit/model-catalog-scope.test.js`.
- **OpenProxy comparison**: `src/server/api/models_alias.rs` (CRUD) and
  `resolve_model_alias_from_map` at `src/core/model/mod.rs:329`.
- **Rust migration requirements**: support both string and object alias
  values; single-hop resolution; builtin alias table.
- **Verification status**: VERIFIED.
- **Unresolved questions**: none.

### ME-05 — Provider inference from bare model-name prefixes

- **Description**: When no alias matches, `inferProviderFromModelName` applies
  an ordered regex list (first match wins, default `"openai"`).
- **Source**: `open-sse/services/model.js`, `MODEL_PREFIX_PROVIDERS` 126-149,
  `inferProviderFromModelName` 155-159, used at 118-122.
- **Trigger**: bare model id with no alias hit.
- **Inputs**: lowercased model name.
- **Processing**: ordered rules — `codex-auto-review`→codex; `gpt-[56].*`,
  `gpt-6-*`, `gpt-daybreak-*`, `gpt-reserve*`→codex; `claude-*`→anthropic;
  `(us|eu|ap|global).(anthropic|meta|amazon|mistral|xai).*`→bedrock;
  `gemini-*`→gemini; `gpt-*`→openai; `o[134]*`→openai; `deepseek-*`→openrouter;
  fallback `openai`.
- **Outputs**: provider id string.
- **Side effects**: none.
- **Dependencies**: none (pure).
- **Error cases**: empty name → `"openai"`.
- **Edge cases**: regexes run on lowercased name; `gpt-4o` does NOT match the
  codex rules → `openai`; Bedrock inference-profile ids route to bedrock.
- **Test evidence**: `tests/unit/codex-auto-review-routing.test.js`,
  `tests/unit/claude-bare-model-fallback.test.js`,
  `tests/unit/model-routing.test.js`,
  `tests/unit/hf-model-routing.test.js`,
  `tests/unit/kiro-model-normalization.test.js`.
- **OpenProxy comparison**: check `src/core/model/mod.rs` for an equivalent
  prefix-inference table (file is 696 lines; inference section not fully read —
  mark PARTIAL pending targeted check).
- **Rust migration requirements**: replicate exact regex set, order, and
  default; keep rules data-driven (config/constants).
- **Verification status**: VERIFIED (JS side); OpenProxy side PARTIAL.
- **Unresolved questions**: confirm OpenProxy implements the codex-only gpt-*
  rules and the anthropic→claude OAuth fallback chain.

### ME-06 — `fallbackToClaudeOAuth`

- **Description**: After core resolution, if the inferred provider is
  `anthropic` (API-key lane) but no active `anthropic` connection exists while
  an active `claude` (OAuth) connection does, the provider is rewritten to
  `claude`.
- **Source**: `src/sse/services/model.js`, `fallbackToClaudeOAuth` 100-107,
  called at line 78.
- **Trigger**: bare `claude-*` model ids resolving to provider `anthropic`.
- **Inputs**: resolved `{provider, model}`; DB `getProviderConnections`.
- **Processing**: two DB queries (`isActive:true` per provider); rewrite only
  when anthropic has zero active and claude has ≥1.
- **Outputs**: possibly `{provider:"claude", model}`.
- **Side effects**: DB reads.
- **Dependencies**: `getProviderConnections`.
- **Error cases**: DB errors propagate.
- **Edge cases**: explicit `anthropic/model` strings bypass this (only applied
  to alias/inference path results? — actually applied to the result of
  `getModelInfoCore` for ALL bare-name resolutions including alias hits that
  resolved to anthropic).
- **Test evidence**: `tests/unit/claude-bare-model-fallback.test.js`.
- **OpenProxy comparison**: verify equivalent in `src/core/model/mod.rs`
  `get_model_info` (PARTIAL — not confirmed).
- **Rust migration requirements**: same conditional rewrite; must run after
  alias resolution, before returning.
- **Verification status**: VERIFIED.
- **Unresolved questions**: exact scope — whether it also rewrites results from
  user-defined aliases (code path suggests yes).

### ME-07 — Upstream model id & thinking-suffix resolution (`getModelUpstreamId`)

- **Description**: Maps the client-facing model id to the id sent upstream,
  honoring registry `upstreamModelId`, `(level)` thinking suffixes, and tiered
  variant ids (`<base>-<tier>`). Thinking tier can come from the suffix or the
  request body (`reasoning_effort`, `output_config.effort`,
  `reasoning.effort`, or `thinking.budget_tokens` thresholds: >16384→high,
  ≤4096→low, else medium; `xhigh`/`max`→high, `minimal`→low).
- **Source**: `open-sse/config/providerModels.js`, `getModelUpstreamId`
  95-133; `findModel` 30-41 (suffix-stripping `(...)$` and Kiro
  dash/dot normalization via `DOT_VERSION_PROVIDERS` = {kr, kiro}).
- **Trigger**: `handleChatCore` line 129 (`upstreamModel`), also used by
  modality/strip lookups.
- **Inputs**: provider alias, model id (may carry `(level)` suffix), client
  body.
- **Processing**: strip trailing `(...)`; resolve tier; try `<base>-<tier>`
  registry entry first, then base; emit `upstreamModelId || id` plus suffix
  (preset suffix on the resolved id wins when a tier was requested); special
  codex `CODEX_REVIEW_SUFFIX` strip for alias `cx`; fallback `baseId + suffix`.
- **Outputs**: upstream model string.
- **Side effects**: none.
- **Dependencies**: `PROVIDER_MODELS` (built from provider registry),
  `normalizeModelId`, `CODEX_REVIEW_SUFFIX`, `isMuseSparkModel`.
- **Error cases**: unknown model → returns `baseId + suffix` unchanged
  (passthrough).
- **Edge cases**: `(xhigh)`/`(max)` collapse to `high`; nested parens in suffix
  regex `\([^()]+\)\s*$`; Kiro `claude-sonnet-4-5` ≈ `claude-sonnet-4.5`.
- **Test evidence**: `tests/unit/v1-models-thinking-levels.test.js`,
  `tests/unit/kiro-model-normalization.test.js`,
  `tests/unit/model-context-marker.test.js`,
  `tests/unit/codex-registry-model-routing.test.js`.
- **OpenProxy comparison**: search `src/core` for upstream-id/thinking-suffix
  handling (likely in `src/core/chat` or model catalog) — PARTIAL, not yet
  located.
- **Rust migration requirements**: port tier resolution order and suffix
  re-append rules exactly; keep `DOT_VERSION_PROVIDERS` behavior.
- **Verification status**: VERIFIED.
- **Unresolved questions**: where OpenProxy performs equivalent upstream-id
  mapping.

### ME-08 — Combo detection

- **Description**: A slashless model string matching a `combos` row by `name`
  (with non-empty `models` array) is a combo. `combo.kind` exists in the schema
  (`webSearch`/`webFetch` used only for `/v1/models` metadata); chat routing
  uses `settings.comboStrategy` or per-combo `comboStrategies[name].fallbackStrategy`,
  default `"fallback"`.
- **Source**: `src/sse/services/model.js` `getComboModels` 85-94;
  `src/lib/db/repos/combosRepo.js` `getComboByName` (SELECT by name);
  `src/sse/handlers/chat.js` 110-116, 197-204; `src/app/api/v1/models/route.js:406-407`.
- **Trigger**: every chat request before account selection.
- **Inputs**: model string; `combos` table; `settings`.
- **Processing**: `modelStr.includes("/")` short-circuits to null; else DB lookup
  by exact name; returns `combo.models` array.
- **Outputs**: `string[] | null`.
- **Side effects**: DB read.
- **Dependencies**: `combosRepo`, `getSettings`.
- **Error cases**: combo with empty `models` → treated as non-combo (null) →
  falls to alias/inference resolution.
- **Edge cases**: nested combos — a combo member that is itself a combo name is
  handled recursively via `handleSingleModelChat` (chat.js:197-261).
- **Test evidence**: `tests/unit/combo-*.test.js` (routing, presets,
  capabilities), `tests/unit/v1-models-combo-context.test.js`.
- **OpenProxy comparison**: `get_combo_models_from_data`
  (`src/core/combo/mod.rs:893`) and `Combo` type in `src/types`.
- **Rust migration requirements**: exact-name match; empty models → not a
  combo; recursion for nested combos.
- **Verification status**: VERIFIED.
- **Unresolved questions**: whether `combo.kind` affects chat routing beyond
  `/v1/models` listing (no evidence found).

### ME-09 — Provider-node prefix routing

- **Description**: User-defined provider nodes (`providerNodes` table, types
  `openai-compatible`, `anthropic-compatible`, `custom-embedding`) expose a
  `prefix`; a `prefix/model` request whose prefix is not reserved resolves to
  `{provider: node.id, model}`. Dynamic providers materialize as
  `openai-compatible-<id>` / `anthropic-compatible-<id>` handled specially by
  `BaseExecutor.buildUrl`/`buildHeaders`.
- **Source**: `src/sse/services/model.js` 44-62;
  `open-sse/executors/base.js` `buildUrl` 30-44, `buildHeaders` 46-76;
  `open-sse/services/provider.js` `resolveOpenAICompatibleApiType`.
- **Trigger**: `provider/model` strings with unknown prefix.
- **Inputs**: `providerNodes` rows with `prefix`, `type`, `id`.
- **Processing**: three sequential `find` over node lists by `prefix`.
- **Outputs**: `{provider: node.id, model}` or fall through to core result.
- **Side effects**: DB reads.
- **Dependencies**: `getProviderNodes`, node→provider mapping (node id doubles
  as provider id for dynamic providers).
- **Error cases**: no matching node → core resolution result used.
- **Edge cases**: reserved prefixes (all registry ids/aliases) can never be
  claimed by a node — prevents shadowing built-ins.
- **Test evidence**: `tests/unit/provider-custom-models.test.js`,
  `tests/unit/model-test-routing.test.js`.
- **OpenProxy comparison**: `src/server/api/provider_models.rs`,
  `src/core/executor/default.rs` — verify node prefix resolution exists.
- **Rust migration requirements**: preserve reserved-prefix guard and the
  three node-type lookups; dynamic provider executor URL/header rules.
- **Verification status**: VERIFIED.
- **Unresolved questions**: precedence when multiple nodes share a prefix
  (first `find` wins; ordering = DB order — unspecified).

### ME-10 — Context marker stripping (`[1m]` etc.)

- **Description**: Claude Code marks 1M-context requests as `<model>[1m]`; the
  marker is stripped before resolution and re-appended to the *displayed*
  requested model (`requestedModel`) so logs show `<model>[1m]`; the capability
  itself travels in the `anthropic-beta` header.
- **Source**: `src/sse/handlers/chat.js` 55-59, 187;
  `open-sse/utils/modelMarkers.js` `stripModelContextMarker`.
- **Trigger**: chat requests whose `body.model` ends with `[<marker>]`.
- **Inputs**: `body.model`.
- **Processing**: strip marker → resolve clean model → pass
  `requestedModel = "<model>[<marker>]"` into `handleSingleModelChat` for
  logging/routing display.
- **Outputs**: modified `body.model`; optional display suffix.
- **Side effects**: mutates `body.model`.
- **Dependencies**: `modelMarkers.js`.
- **Error cases**: none observed.
- **Edge cases**: marker must not reach combo/alias/provider resolution (would
  match nothing).
- **Test evidence**: `tests/unit/model-context-marker.test.js`.
- **OpenProxy comparison**: verify equivalent in `src/core/chat` or request
  preprocessing — PARTIAL.
- **Rust migration requirements**: strip before resolution; preserve marker in
  client-facing/logging model name only.
- **Verification status**: VERIFIED.
- **Unresolved questions**: full set of recognized markers (file
  `modelMarkers.js` not fully read).

### ME-11 — Model catalog metadata lookups

- **Description**: `PROVIDER_MODELS` (built from the provider registry) powers
  per-model metadata: `getModelTargetFormat`, `getModelSupportedFormats`,
  `getModelType` (kind), `getModelStrip`, `getModelQuotaFamily`,
  `findModelName`, `isValidModel`, `getDefaultModel`, `getModelMeta`.
  `findModel` matches by exact `id`, tolerates trailing `(...)` suffixes, and
  for `kr`/`kiro` normalizes dash↔dot version separators. OpenCode-family
  aliases (`oc`, `opencode`, `ocg`, `opencode-go`, `ocz`, `opencode-zen`)
  have family-regex fallbacks for unknown ids (`opencodeFamilyFormats`,
  `isMuseSparkModel` → `openai-responses`).
- **Source**: `open-sse/config/providerModels.js` 14-164;
  `open-sse/providers/index.js` (PROVIDER_MODELS construction);
  `open-sse/providers/models/schema.js`, `helpers.js`.
- **Trigger**: chatCore transport/format/strip/type decisions; `/v1/models`
  listing; `isValidModel` in `src/shared/constants/models.js:27-36`
  (passthrough for `passthroughModels` providers and OpenAI-compatible nodes).
- **Inputs**: provider alias, model id.
- **Processing**: `findModel` → registry entry → field extractors; family
  fallbacks only for OpenCode aliases.
- **Outputs**: format/type/strip/quota-family metadata or null.
- **Side effects**: none (static data).
- **Dependencies**: provider registry `models` arrays.
- **Error cases**: unknown provider/model → null / passthrough defaults.
- **Edge cases**: `supportedFormats` undeclared → null → transport guard
  allows sourceFormat-matched endpoint (chatCore.js:102-105).
- **Test evidence**: `tests/unit/provider-models-minimax-m3.test.js`,
  `tests/unit/opencode-go-transport-routing.test.js`,
  `tests/unit/opencode-go-models.test.js`, `tests/unit/use-model-caps-alias-fallback.test.js`,
  `tests/unit/models-route-shadow-dedupe.test.js`.
- **OpenProxy comparison**: `src/core/model/catalog.rs`,
  `catalog_overlay.rs`, `src/server/api/{provider_models,model_merge,
  models_custom,models_disabled,v1_models}.rs`.
- **Rust migration requirements**: port the registry-derived metadata model
  (targetFormat, supportedFormats, kind/type, strip, quotaFamily,
  upstreamModelId) and OpenCode family fallbacks.
- **Verification status**: VERIFIED.
- **Unresolved questions**: full PROVIDER_MODELS generation logic in
  `open-sse/providers/index.js` not read line-by-line (PARTIAL on construction
  details; consumption API verified).

---

## Cross-cutting notes

- Resolution order for a chat request: strip context marker → key-access check
  → bypass → `getComboModels` (combo fast-path) → `getModelInfo`
  (local alias → node prefix → combo sentinel → core parse → DB alias →
  builtin alias → prefix inference → claude-OAuth fallback). See routing.md.
- `resolveProviderId` (`src/shared/constants/providers.js:124`) is a SECOND,
  coarser alias layer used inside auth/fallback (`FREE_PROVIDERS`, category
  maps) — distinct from `resolveProviderAlias` in model.js. Both must be
  ported; they can disagree for providers present in one table but not the
  other.
- `isValidModel` exists in two flavors: core (registry lookup,
  `providerModels.js:43-48`) and shared wrapper that force-allows
  OpenAI-compatible nodes and `passthroughModels` providers
  (`src/shared/constants/models.js:27-36`).<|end_message|><|message_model|>write<|content_invoke_tool_json|>{