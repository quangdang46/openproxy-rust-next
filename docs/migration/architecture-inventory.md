# Architecture Inventory — Phase 0 Audit

Date: 2026-12-02. Scope: `rust/` (89 crate dirs), `js/9router` (behavioral
reference), `reference/openproxy` (product: single Cargo package `src/` +
`web/` Astro UI — separate git repo). Target architecture per
`docs/migration/true-source-migration-plan.md` (final owner-confirmed layout:
`crates/` holds 100% of Rust source, `web/` holds the OpenProxy UI, CLI inside
the Rust workspace; `reference/openproxy` is a frozen oracle during
transition).

Method: every classification below is based on file inspection
(`Cargo.toml` features, `src/lib.rs` gating, presence of `src/napi.rs`,
`tests/`, `cases.jsonl`, `rust-anything.json`) and `git status`. Nothing here
is inferred from docs alone; doc claims that failed verification are flagged.

---

## 1. Crate classification table

Classes: **SCAFFOLD** = port-format crate (`src/{port,js,utf16,wire}.rs` +
generated `#[napi]` bindings in `lib.rs`, `index.cjs`, `cases.jsonl`), no
typed domain API. **HYBRID** = typed API in `lib.rs` + scaffold gated behind
non-default `napi-compat` feature (+ `src/napi.rs`, `tests/`). **REAL** =
native API, no JS-semantics engine. **UNVERIFIED** = no recorded-case oracle
or no status row. **OBSOLETE** = superseded.

Important nuance (from `real-crate-migration.md` §1, re-verified): `RUST_PASS`
in `module-status.md` certifies the *JS-semantics port* reproduces recorded
JS behavior — it does NOT mean the API is idiomatic. Nearly every "verified"
crate is still SCAFFOLD. Many rows also ported only part of the JS module
(`js_only` exports remain in JS).

### HYBRID (6) — the `max-tokens` pattern

| Crate | Typed API (lib.rs) | Evidence |
|-------|--------------------|----------|
| `rust/max-tokens` | `MaxTokensInput`, `adjust_max_tokens(&MaxTokensInput, Option<f64>) -> f64` | `src/lib.rs`, `src/napi.rs`, `tests/{unit,recorded}.rs`, `Cargo.toml` `[features] napi-compat` |
| `rust/model-markers` | `strip_model_context_marker(&str) -> StrippedModel`, `ContextMarker` enum | same shape; `tests/` |
| `rust/cline-auth` | `cline_access_token(&str)`, `cline_authorization_header(&str)` | same shape; `tests/` |
| `rust/cursor-resp` | `cursor_to_openai_response(&Value) -> Option<&Value>` (Value passthrough) | same shape; `tests/` |
| `rust/db-migrations` | `Migration`, `MIGRATIONS`, `latest_version() -> u32` | same shape; `tests/` |
| `rust/responses-stream-helpers` | typed API landed in commit `a8bcb20` (HEAD at audit time) | `src/napi.rs`, `tests/{unit,recorded}.rs`, `napi-compat` feature |

### REAL (1)

| Crate | Role | Evidence |
|-------|------|----------|
| `rust/js-bridge` | Shared JS-semantics helpers (`js.rs`, `utf16.rs`) consumed by ~87 scaffold crates; no napi, no port.rs | `src/{lib,js,utf16}.rs` only; `Cargo.toml` has no napi deps. Permanent until last scaffold is gone (`real-crate-migration.md` §1). |

### UNVERIFIED (2)

| Crate | Why unverified | Evidence |
|-------|----------------|----------|
| `rust/muse-web-prompt` | Has `src/port.rs` (730 lines) + `index.cjs` but **no `cases.jsonl`, no `rust-anything.json`, no `oracle.mjs`** — never diffed; no `module-status.md` row | dir listing; `module-status.md` has no `muse` row |
| `rust/claude-to-openai` | **Untracked in git** (`?? rust/claude-to-openai/`) — in-flight port of `open-sse/translator/response/claude-to-openai.js` by another agent; has `cases.jsonl`/`oracle.mjs`/`rust-anything.json` but no status row yet | `git status`; `module-status.md` |

### IN-FLIGHT note

- `rust/responses-stream-helpers`: the previously-uncommitted conversion
  (modified `Cargo.toml`/`lib.rs`/`build.rs` + new `src/napi.rs` + `tests/`)
  was **committed during this audit** as `a8bcb20 feat(rust): convert
  responses-stream-helpers to real crate`. It is now HYBRID, not in-flight.
  The only remaining uncommitted work in `rust/` is the untracked
  `rust/claude-to-openai/` scaffold above — do not touch; another agent owns
  it.

### SCAFFOLD (80) — all other `rust/*/` dirs

`account-fallback`, `antigravity-to-openai-request`, `aws-credentials`,
`aws-event-stream`, `aws-sigv4`, `capacity-adapter`, `chatgpt-web-delta`,
`claude-cloaking`, `claude-signature`, `client-detector`, `cline-envelope`,
`codex-tool-schema`, `combo-utils`, `commandcode-headers`,
`commandcode-models`, `commandcode-to-openai`, `copilot-models`,
`cursor-checksum`, `cursor-models`, `cursor-protobuf`,
`deepseek-pow`, `deepseek-stream-format`, `deepseekwebtools-rs`,
`empty-failover`, `error-utils`, `gemini-cookies`, `gemini-to-openai`,
`gemini-to-openai-request`, `gemini-web-capabilities`,
`gemini-web-mode-selection`, `grok-cli-models`, `grok-web-tools`,
`image-sniff`, `kimchi-models`, `kiro-external-idp`, `kiro-session-replay`,
`kiro-to-openai`, `minimax-code-usage`, `model-catalog`, `model-utils`,
`nous`, `oauth-provider-helpers`, `ollama-to-openai`, `openai-format`,
`openai-to-antigravity`, `openai-to-commandcode`, `openai-to-cursor-request`,
`openai-to-ollama`, `opencode-fingerprint`, `provider-capabilities`,
`provider-models`, `provider-pricing`, `provider-utils`, `qoder-constants`,
`qoder-context-tier`, `qoder-cosy`, `qoder-encoding`, `qoder-models`,
`qoder-queue`, `qoder-sse`, `reasoning-content-injector`, `responsesapi-rs`,
`rtk-autodetect`, `rtk-filters`, `rtk-system-inject`, `session-manager`,
`sse`, `sse-utils`, `stream-helpers`, `systemone-router`, `thinking-levels`,
`token-refresh`, `tool-deduper`, `translator-concerns`, `upstream-headers`,
`usage-tracking`, `web-cookie-auth`, `web-tools`, `zed-auth`.

Verification status per crate is in `module-status.md` (all listed rows are
`RUST_PASS` except where noted). Known partial ports (`js_only` remainder
stays in JS): `token-refresh` (4 of many exports), `aws-credentials` (2 of
4), `zed-auth` (6 pure exports; RSA/fetch stay JS), `responses-stream-helpers`
(2 of 4 exports ported), `translator-concerns` (35 of ~38; `buildChunk`,
`fetchImageAsBase64`, `prefetchRemoteImages` js_only), `combo-utils`,
`account-fallback` (consts stay JS), `capacity-adapter`, `cursor-protobuf`
(request builders js_only), `cursor-checksum`, `claude-cloaking`,
`opencode-fingerprint`, `web-tools`, `aws-event-stream` (`parseEventFrame`
js_only), `session-manager` partially nondeterministic, `model-catalog`,
`sse-utils`, `qoder-queue`, `db-helpers`, `error-utils`, `client-detector`
(full), `codex-tool-schema`, `minimax-code-usage`, `gemini-web-*`,
`deepseek-stream-format`, `kiro-external-idp`, `qoder-context-tier`,
`qoder-sse`, `oauth-provider-helpers` (`fetchKiroProfileArn` js_only),
`grok-cli-models`, `kimchi-models`, `commandcode-models`, `copilot-models`,
`qoder-models`, `systemone-router`, `nous`, `cline-envelope`. Treat each as
"real only for the ported surface" (`real-crate-migration.md` §7).

### OBSOLETE (0)

None identified. `rust/PORT_MAP.md` is a stray generated file at `rust/`
root (not a crate); `port-map.md` in docs is stale (claims "1 of 302 units
ported" — predates the ~80-crate corpus).

### Odd variants worth noting

- `rust/web-tools`: different scaffold shape — `src/napi_api.rs` behind a
  **default-on** `napi` cargo feature (`Cargo.toml`: `default = ["napi"]`);
  `pub mod port` is always available, so rlib consumers must use
  `default-features = false`. Only scaffold crate that can be an rlib dep
  today.
- `rust/deepseekwebtools-rs`: the **only** scaffold with a sibling-crate
  path dep — `webtools-rs = { path = "../web-tools", default-features =
  false }` (`Cargo.toml:17`). Also has stray `src/domain.tmp` /
  `src/helpers_body.tmp` files and inlined duplicates where the napi
  collision prevented reuse (see §2).
- `rust/copilot-models`: no `cases.jsonl` (module has no recordable
  exports; 4036-case *manual* parity per `module-status.md:30`). Still
  SCAFFOLD.

---

## 2. Dependency graph

### rust/* internal deps (from `Cargo.toml` inspection)

- **`js-bridge`**: depended on by **87 of 89** crates via
  `js-bridge = { path = "../js-bridge" }`. The 6 HYBRID crates make it
  optional under `napi-compat`. `js-bridge` itself has zero path deps.
- **`web-tools`**: depended on only by `deepseekwebtools-rs`
  (`default-features = false` to avoid its default `napi` feature).
- **No other sibling path deps exist.** Every other crate is a leaf.

### The napi `#[napi]` export collision

Every SCAFFOLD `src/lib.rs` unconditionally defines `#[napi]`-annotated
exports (e.g. `rust/usage-tracking/src/lib.rs:34` `#[napi(js_name =
"addBufferToUsage")]`). Two such crates linked into one Rust binary produce
duplicate napi module registration → link/compile failure. Evidence:
`module-status.md` row for `ollama-to-openai` records helpers were
**inlined** because "concerns-rs rlib has napi collision"; same for
`gemini-to-openai` and `commandcode-to-openai`. Consequences:

- Scaffold crates **cannot** be `rlib` path-deps of each other or of
  `reference/openproxy` unless their napi surface is feature-gated first
  (the `max-tokens`/`web-tools` pattern).
- `reference/openproxy` today consumes `port::*` functions directly (rlib
  usage) — proven for `qoder-cosy` and `usage-tracking`
  (`rust-crate-integration.md` smoke test; `reference/openproxy/
  Cargo.toml:167,174`). The napi items in those lib.rs files are dead
  weight but compile.

### reference/openproxy → rust/* deps

| Dep | Path | Usage |
|-----|------|-------|
| `qoder-cosy` | `../../rust/qoder-cosy` (`Cargo.toml:167`) | `qoder_cosy::port::build_cosy_headers(...) -> Value` in `src/core/executor/qoder.rs:~1759`; oracle replay `tests/qoder_cosy_oracle.rs` |
| `usage-tracking` (`usagetracking-rs`) | `../../rust/usage-tracking` (`Cargo.toml:174`) | `usage_tracking::port::*` |

Caveat (`rust-crate-integration.md` §Caveats): the `../../rust/*` path is
monorepo-relative and breaks outside this checkout — vendoring or workspace
merge is an open decision (§6).

### Duplicated inlined logic inside rust/* (collision workaround)

`ollama-to-openai`, `gemini-to-openai`, `commandcode-to-openai` each inlined
`toOpenAIUsage`/`toOpenAIFinish`/`reasoningDelta`/`buildChunk`/
`fallbackToolCallId` instead of depending on `translator-concerns`
(`module-status.md` rows 261–264). `deepseekwebtools-rs` reuses
`web-tools` rlib but still needed staged/n<li> duplication for nonce
plumbing. These are **three-plus copies of the same concern logic** that a
shared-types/shared-concerns crate must consolidate.

---

## 3. Duplicate logic map — rust/* ports vs reference/openproxy/src

`reference/openproxy` already hand-ported much of 9router in idiomatic Rust.
Every row below is business logic existing in BOTH places; per
`real-crate-migration.md` §2.4/AGENTS rule 5, the loser must be deleted in
the same PR that wires the winner — never keep both.

### Confirmed divergences (different source or different semantics)

| rust/* crate (9router JS source) | openproxy module | Divergence |
|---|---|---|
| `rust/max-tokens` ← `open-sse/translator/formats/maxTokens.js` (`adjustMaxTokens(body, ceiling)`, number-or-echo) | `src/core/translator/helpers/max_tokens_helper.rs` ← claims port of `open-sse/translator/helpers/maxTokensHelper.js` (**file does not exist** in `js/9router` or `reference/9router` — verified by `find`); plus **two more private copies**: `adjust_max_tokens` in `src/core/translator/request/claude_to_openai.rs:47` and `openai_to_claude.rs:513` | **3 competing implementations + the crate.** Owner must pick the authoritative JS function before wiring (`real-crate-migration.md` §1 "Action for owner" — still unresolved). |
| `rust/web-tools` ← `open-sse/translator/webTools.js` (9router JS) | `src/core/translator/helpers/web_tools.rs` — header says "Port of **OmniRoute** `open-sse/translator/webTools.ts`" | Different upstream source (OmniRoute TS vs 9router JS). Which is authoritative? |
| `rust/deepseekwebtools-rs` ← `open-sse/translator/deepseekWebTools.js` | `src/core/translator/helpers/deepseek_web_tools.rs` — "Port of **OmniRoute** `deepseekWebTools.ts` (564 lines)" | Same OmniRoute-vs-9router question. |

### Structural overlaps (same JS source, parallel Rust ports)

| rust/* crate(s) | openproxy module(s) | Notes |
|---|---|---|
| `translator-concerns` (5494-line port.rs, 35 exports) | `src/core/translator/concerns/{claude_message,kiro_conversation}.rs`, `src/core/translator/helpers/{tool_call_helper,modality_helper,image_helper,openai_helper,...}.rs` | Largest oracle (6867 cases). openproxy split it differently. |
| `sse`, `stream-helpers`, `responses-stream-helpers`, `responsesapi-rs`, `openai-format` | `src/core/translator/*`, `src/server/*` SSE paths, `src/core/media/responses/` | Streaming hot path; needs shared `Chunk`/`Usage` types first (plan §2.3 warning). |
| `rtk-filters`, `rtk-autodetect`, `rtk-system-inject` | `src/core/rtk/{apply_filter,autodetect,system_inject,filters/}.rs` | openproxy also has `headroom.rs` (3065 lines), `smartcrusher.rs` — features 9router may not have. |
| `usage-tracking` | `src/core/usage/{tracker,request_logger,pricing,quota_fetcher}.rs` | **Already a cargo dep** — verify call-site parity coverage. |
| `combo-utils`, `account-fallback`, `empty-failover`, `systemone-router`, `capacity-adapter` | `src/core/combo/{smart,empty_failover,capacity_adapter,ordering,fusion,hedging,auto_combo,capabilities,shadow}.rs`, `src/core/account_fallback/mod.rs` | openproxy combo is a superset (fusion/hedging/shadow/auto_combo have no 9router crate). |
| `model-catalog`, `model-utils`, `model-markers`, `provider-models`, `provider-utils`, `provider-capabilities`, `provider-pricing`, `thinking-levels` | `src/core/model/{catalog,catalog_overlay}.rs` + `provider_catalog.json`, `src/core/executor/provider.rs`, `src/core/usage/pricing.rs` | openproxy embeds a `provider_catalog.json` snapshot — drift risk vs `config/providerModels.js`. |
| `qoder-{cosy,encoding,constants,context-tier,queue,sse,models}` | `src/core/executor/qoder.rs` | `qoder-cosy` already a dep; other qoder crates' logic likely inlined in `qoder.rs`. |
| `cursor-{protobuf,checksum,models,resp}` | `src/core/executor/cursor.rs`, `src/core/executor/cursor/` | cursor-protobuf request builders are js_only anyway. |
| `oauth-provider-helpers`, `token-refresh`, `zed-auth`, `nous`, `kiro-external-idp`, `cline-auth`, `cline-envelope`, `web-cookie-auth`, `gemini-cookies`, `minimax-code-usage` | `src/oauth/*` (24 modules incl. `refresh/`, `zed_auth.rs`, `zed_credentials.rs`, `nous.rs`, `kiro.rs`, `minimax_code.rs`, `minimax_lease.rs`), `src/web_login/*` | Large overlap; openproxy oauth is organized per-provider. |
| `aws-{credentials,event-stream,sigv4}` | `src/core/executor/bedrock.rs` (presumed; SigV4/event-stream used there) | Verify call sites before porting. |
| `deepseek-pow` | `src/core/executor/deepseek_pow.rs` | Direct name match. |
| `session-manager`, `client-detector`, `upstream-headers`, `error-utils`, `sse-utils`, `db-helpers`, `db-migrations` | `src/core/utils/`, `src/server/*`, `src/db/sqlite/{migrations,schema}.rs` | Infra-level overlap; lowest risk, lowest value. |
| `image-sniff` | `src/core/media/image/` (presumed) | Verify. |
| `commandcode-headers`, `commandcode-models`, `commandcode-to-openai`, `openai-to-commandcode` | `src/core/executor/commandcode.rs`, `src/core/translator/{request/openai_to_commandcode,response/commandcode_to_openai}.rs` | NDJSON/binary-ish format handled inside executor per open-sse AGENTS.md. |
| `gemini-to-openai{,-request}`, `kiro-to-openai`, `ollama-to-openai`, `openai-to-{antigravity,ollama,cursor-request,commandcode}`, `antigravity-to-openai-request`, `claude-to-openai` (in-flight) | `src/core/translator/{request,response}/*` — openproxy already has ALL of: `claude_to_openai`, `openai_to_claude`, `openai_to_gemini`, `openai_to_kiro`, `openai_to_vertex`, `claude_to_kiro`, `kiro_to_claude`, `openai_responses`, `openai_to_antigravity`, `gemini_to_openai`, `kiro_to_openai`, `ollama_to_openai`, `commandcode_to_openai`, `cursor_to_openai` | **Every ported translator pair already has an openproxy Rust counterpart.** The rust/* crates are parity oracles, not missing functionality. |
| `grok-web-tools`, `chatgpt-web-delta`, `gemini-web-*`, `deepseek-stream-format`, `muse-web-prompt`(unverified), `opencode-fingerprint`, `claude-cloaking`, `zed-auth` | `src/core/executor/{grok_web,chatgpt_web,gemini_cli?,deepseek_web,...}.rs`, `src/core/media/*` | Web-automation executors; openproxy uses `wreq`/chromiumoxide instead of JS browser tooling — semantics may legitimately differ. |
| `codex-tool-schema`, `tool-deduper`, `reasoning-content-injector`, `empty-failover` | `src/core/translator/helpers/tool_call_helper.rs`, `src/core/combo/empty_failover.rs` | Concern-level overlap. |
| `provider-capabilities`, `capacity-adapter`, `systemone-router` | `src/core/combo/{capabilities,capacity_adapter,smart}.rs` | Verified header claims above. |

**Net:** the rust/* corpus is best understood as a *verified behavioral
oracle library*, while `reference/openproxy/src` is the *product*. The
migration question per unit is "which implementation is authoritative, and
does the crate add fidelity the hand-port lacks?" — answered per-module by
diffing `port::*` against the openproxy function on recorded cases
(`rust-crate-integration.md` recommended order).

---

## 4. Feature matrix

Legend: ✅ covered · ◐ partial · ❌ missing/none found · ? UNKNOWN.

| Capability | 9router JS (`js/9router`) | rust/* port coverage | openproxy Rust (`reference/openproxy/src`) | openproxy web UI (`web/src`) | CLI (`src/cli`) |
|---|---|---|---|---|---|
| Provider registry/executors | `open-sse/providers/registry/` (149 files), `executors/` (48 files) | Scattered: per-provider model/credential crates only; **no executor crates** | ✅ `core/executor/` ~38 provider modules + `ProviderExecutor` trait | ✅ `pages/dashboard/providers/` | ✅ `provider` cmd group (list/add/edit/delete/enable/disable/test/oauth/node/models/…) |
| Request translation | `translator/request/` 13 files | 10 crates: `antigravity-to-openai-request`, `commandcode-to-openai`, `gemini-to-openai-request`, `kiro-to-openai`, `ollama-to-openai`, `openai-to-{antigravity,commandcode,cursor-request,ollama}`, `openai-format`, `claude-to-openai`(in-flight). Missing: `openai-to-{claude,gemini,kiro,vertex}`, `claude-to-kiro`, `openai-responses` | ✅ all pairs incl. vertex/kiro/responses (`core/translator/request/`) | ◐ `pages/dashboard/translator/` exists | ✅ `translator` cmd |
| Response translation | `translator/response/` 10 files | 8 crates: `cursor-resp`, `gemini-to-openai`, `kiro-to-openai`, `ollama-to-openai`, `openai-to-antigravity`, `commandcode-to-openai`, `claude-to-openai`(in-flight), `responsesapi-rs`/`openai-format` adjacent. Missing: `kiro-to-claude`, `openai-responses`, `openai-to-{claude,gemini}` | ✅ all (`core/translator/response/`) | ◐ same translator page | ✅ same |
| Translator concerns | `translator/concerns/` 1786 lines | `translator-concerns` (35/38 exports) | ✅ `core/translator/concerns/` + helpers | n/a | n/a |
| Streaming / SSE | `open-sse/utils/{sse,stream}.js`, `handlers/chatCore/` | `sse`, `stream-helpers`, `responses-stream-helpers`(hybrid), `qoder-sse`, `deepseek-stream-format`, `aws-event-stream` | ✅ axum SSE throughout `server/`, `core/chat` | ✅ usage live stream, console-log | ✅ `route`, `chat`, `completion` stream output |
| Tool calling | concerns/toolCall + per-format | `translator-concerns` (partial), `codex-tool-schema`, `tool-deduper`, `web-tools`, `deepseekwebtools-rs`, `opencode-fingerprint`, `claude-cloaking` | ✅ `core/translator/helpers/tool_call_helper.rs` etc. | ◐ via chat/endpoint pages | ✅ via `chat`/`route` |
| OAuth / credential lifecycle | `src/lib/oauth/` (services+providers+utils ~6k lines), `open-sse/services/tokenRefresh/` | Helpers only: `oauth-provider-helpers`, `token-refresh`(partial), `zed-auth`(partial), `nous`, `kiro-external-idp`, `cline-auth`, `web-cookie-auth`, `gemini-cookies`, `minimax-code-usage`, `kiro-session-replay`, `aws-credentials`(partial). **No provider-flow crates** | ✅ `src/oauth/` 24 modules + `refresh/` + `web_login/` (chromiumoxide CDP) | ✅ providers page OAuth flows, `WebLoginButton` | ✅ `provider oauth`, `auth login/logout/whoami` |
| Usage / quota / pricing | `open-sse/services/usage/` (3966 lines), `src/lib/usageDb` | `usage-tracking` (11 pure fns), `provider-pricing`, `minimax-code-usage`, `qoder-sse` usage canonicalization | ✅ `core/usage/` (tracker, pricing, quota_fetcher, request_logger) + `server/api/{usage,quota_*}` | ✅ `pages/dashboard/{usage,quota}` | ✅ `usage`, `quota` cmds |
| Combos / fallback | `open-sse/services/{combo,accountFallback,emptyFailover,systemoneRouter,capacityAdapter}.js` | `combo-utils`, `account-fallback`, `empty-failover`, `systemone-router`, `capacity-adapter` (all scaffold) | ✅ `core/combo/` (9 modules) + `core/account_fallback/` — superset (fusion/hedging/shadow/auto_combo) | ✅ `pages/dashboard/combos` | ✅ `combo` cmds |
| RTK token saver | `open-sse/rtk/` (filters, autodetect, systemInject, headroom, caveman, ponytail) | `rtk-filters`, `rtk-autodetect`, `rtk-system-inject` (caveman/ponytail/headroom **not ported**) | ✅ `core/rtk/` (apply_filter, autodetect, constants, headroom 3065L, smartcrusher, system_inject) — different feature set | ✅ `pages/dashboard/{compression,token-saver}` | ✅ `tool`/settings-related cmds (? verify) |
| MCP | `src/lib/mcp/`, `src/app/api/mcp/` | ❌ none | ✅ `core/mcp/` (bridge, plugins, server, smart_filter) + `server/api/{mcp,mcp_server}.rs` | ◐ cli-tools page | ✅ `tool` cmd group |
| Media (image/tts/stt/search/embeddings/video) | `open-sse/handlers/{image,tts,stt,search,embedding,video}Providers/` + `src/app/api/media-providers/`, `v1/audio|images|videos|embeddings|search|systemone|web` | `image-sniff`, `gemini-cookies`(web), `muse-web-prompt`(unverified), `web-tools` — modality handlers **not ported** | ✅ `core/media/` (embeddings, image, responses, search, stt, tts, systemone, ollama_local) + `server/api/{media,media_providers,stt,stt_gemini_live}` | ✅ `pages/dashboard/media-providers/` | ✅ `media` cmd group |
| Proxy pools | `src/app/api/proxy-pools/` + deploy routes (netlify/cloudflare/vercel/deno) | ❌ none | ✅ `/api/proxy-pools` CRUD (`server/api/mod.rs:393-396`), `db/sqlite/repo/pool_repo.rs`, `core/proxy/` | ✅ `pages/dashboard/proxy-pools/` | ✅ `pool` cmds + `pool_ext.rs` |
| Web-login (browser cookie capture) | `src/app/api/providers/web-login/`, `webCookieAuth.js`, per-provider cookie flows | `web-cookie-auth`, `gemini-cookies` (helpers only) | ✅ `src/web_login/` (browser, chrome, harvest, identity, profiles, session — chromiumoxide) + `server/api/web_login.rs` | ✅ `WebLoginButton.tsx` | ✅ via `provider`/settings (? exact cmd UNKNOWN) |
| CLI commands | `cli/` package (launcher/tray) + dashboard APIs | n/a (JS-side) | n/a | n/a | ✅ very broad: `provider,key,pool,combo,models,tunnel,mitm,tool,connect,show,translator,media,route,completion,schema,doctor,server,auth,usage,logs,quota,chat,settings,db,sync,pxpipe` (`cli/mod.rs:196-650`) — near agent-first already |
| DB / persistence | `src/lib/db/` SQLite adapter chain + `repos/` | `db-helpers`, `db-migrations` (tiny surface only) | ✅ `src/db/sqlite/` (migrations, schema, repo/, export, import, patch, crypto, watcher, backups) | ✅ `pages/dashboard/db-backups` | ✅ `db` cmds |
| MITM / tunnels / pxpipe / headroom | `src/mitm/`, `src/lib/tunnel/`, `src/lib/pxpipe/`, `src/lib/headroom/`, `cli/` | ❌ none | ✅ `core/mitm/`, `core/tunnel.rs`, `core/headroom`? (rtk/headroom.rs), `server/api/{mitm_config,pxpipe,tunnel,headroom}.rs`, `cli/{mitm,tunnel_rt,pxpipe}.rs` | ✅ `pages/dashboard/{mitm,pxpipe}` | ✅ `mitm`, tunnel via `tunnel`, `pxpipe` cmds |
| Provider models/pricing/capabilities data | `open-sse/config/providerModels.js`, `providers/{capabilities,pricing}.js`, `services/*Models.js` | `provider-models`, `provider-capabilities`, `provider-pricing`, `model-catalog`, `model-utils`, `thinking-levels`, `kimchi/grok-cli/commandcode/copilot/qoder-models` | ✅ `core/model/provider_catalog.json` + `catalog.rs`, `core/usage/pricing.rs`, `core/combo/capabilities.rs` | ✅ provider pages | ✅ `models`, `provider models` |
| Crypto/auth utils | `utils/{cursorChecksum,awsSigv4}.js`, `shared/awsCredentials.js`, `shared/clineAuth.js`, `zedAuth.js` | `cursor-checksum`, `aws-sigv4`, `aws-credentials`, `aws-event-stream`, `cline-auth`, `zed-auth`, `cursor-protobuf` | ✅ inside executors (`cursor/`, `bedrock.rs`, `oauth/zed_*`) — no shared crypto crate | n/a | n/a |

Coverage summary: openproxy Rust backend is **feature-broad already**; the
rust/* corpus adds *verified fidelity* for ~80 JS modules, mostly at
helper/concern level. Biggest port gaps in rust/*: executors (0 crates),
handler/modality cores (0), provider registry data (snapshots inside
data-file crates only), RTK caveman/ponytail, MCP, media handlers, and all
`src/app/api/*` + `src/lib/*` app-layer units (port-map lists ~200
unported units, mostly route handlers/UI-adjacent).

---

## 5. Prioritized migration backlog

Ordered per `true-source-migration-plan.md` §3 priority table, mapped to
concrete crates/modules. Cross-cutting warning from the plan: **"don't
migrate small crates before shared types"** — `Chunk`, `Usage`, `ToolCall`,
`Message`, `FinishReason`, error type, config types must be designed first
(`real-crate-migration.md` §2.3 already flags this for the first
stream/translator crate).

### P0 — foundations (do first, unblocks everything)

1. **Shared types/errors/config crate** — NEW work, no existing crate.
   Candidates to absorb: wire-marker decode/encode (today duplicated in
   every `index.cjs`/`wire.rs`), `Chunk`/`Usage`/`ToolCall` (needed by
   `sse`, `stream-helpers`, all `*-to-openai` response crates,
   `usage-tracking`, `translator-concerns`). Decide home: new
   `crates/shared/types` per target layout, or evolve `js-bridge`.
   *Blocker for all of P0-translation/streaming below.*
2. **Provider/model/credentials domain** — `provider-utils`,
   `provider-models`, `provider-capabilities`, `provider-pricing`,
   `model-catalog`, `model-utils`, `model-markers`(hybrid),
   `thinking-levels`, `oauth-provider-helpers`, per-provider model crates
   (`kimchi/grok-cli/commandcode/copilot/qoder-models`). Reconcile against
   `core/model/provider_catalog.json` + `core/executor/provider.rs` +
   `core/usage/pricing.rs`.
3. **Request/response translation** — `translator-concerns` (split per
   §3 Tier-3 of `real-crate-migration.md`), `openai-format`,
   `responsesapi-rs`, `max-tokens`(hybrid — **blocked on owner
   reconciliation**, §6), all request/response pair crates. Blockers:
   `openai-to-vertex`, `openai-to-gemini`, `openai-to-kiro`,
   `claude-to-kiro`, `openai-responses`, `kiro-to-claude`,
   `openai-to-claude` have **no rust/* crate** — either port fresh or
   declare openproxy's hand-ports authoritative and skip.
4. **Streaming/SSE/tool-calling** — `sse`, `stream-helpers`,
   `responses-stream-helpers`(hybrid), `upstream-headers`,
   `sse-utils`, `tool-deduper`, `codex-tool-schema`,
   `reasoning-content-injector`, `claude-signature`, `commandcode-headers`.
   Blocked on shared `Chunk`/`Usage` (item 1) and on deciding wire-marker
   boundary vs typed SSE events.

### P1 — routing correctness & lifecycle

5. **Account/fallback/combo** — `account-fallback`, `combo-utils`,
   `empty-failover`, `systemone-router`, `capacity-adapter` vs
   `core/combo/*` + `core/account_fallback/`. Largest case corpora
   (7818, 1430, 5666 cases). openproxy is a superset — port = fidelity
   check, not new features.
6. **OAuth/refresh/browser-login** — `token-refresh`(partial),
   `kiro-external-idp`, `zed-auth`(partial), `nous`, `cline-envelope`,
   `web-cookie-auth`, `gemini-cookies`, `minimax-code-usage`,
   `kiro-session-replay`, `cline-auth`(hybrid), `aws-credentials`(partial)
   vs `src/oauth/*` + `src/web_login/*`. Provider *flows* have no crates —
   decide whether openproxy's per-provider modules become the crates.
7. **Usage/quota/pricing** — `usage-tracking`(already dep!),
   `provider-pricing`, `minimax-code-usage`, `qoder-sse` vs
   `core/usage/*`. Lowest-risk first integration candidate.
8. **Persistence** — `db-helpers`, `db-migrations`(hybrid) vs
   `src/db/sqlite/*`. Tiny surface; batch together. Note
   `db-migrations` real API covers only `latestVersion` — the actual
   migration *application* (`up(db)`) stays JS.

### P2 — feature layer / extensions

9. **RTK** — `rtk-filters`, `rtk-autodetect`, `rtk-system-inject` vs
   `core/rtk/*`. openproxy has extra filters (headroom/smartcrusher) and
   lacks caveman/ponytail ports — decide scope.
10. **Media/MCP/web-tools** — `web-tools`, `deepseekwebtools-rs`,
    `image-sniff`, `gemini-web-capabilities`, `gemini-web-mode-selection`,
    `deepseek-stream-format`, `chatgpt-web-delta`, `grok-web-tools`,
    `muse-web-prompt`(unverified — record first), `opencode-fingerprint`,
    `claude-cloaking`, `claude-to-openai`(in-flight) vs `core/media/*`,
    `core/mcp/*`, web executors. OmniRoute-vs-9router authority question
    must be resolved first (§3).
11. **Integrations/crypto** — `cursor-{protobuf,checksum,models}`,
    `aws-{sigv4,event-stream}`, `deepseek-pow`, `qoder-*` family,
    `grok-cli-models`, `zed-auth` remainder vs respective executors.
12. **App-layer units** (~200 unported `src/app/api/*`, `src/lib/*`,
    `cli/` units in `port-map.md`) — mostly route handlers; under the
    crates/ target these become `crates/interfaces/http-api` +
    `crates/interfaces/cli` modules, NOT rust-anything crates. Re-evaluate
    whether rust-anything porting is even the right tool for them.

### Suggested first integration candidates (per `rust-crate-integration.md`)

`qoder-cosy` (already dep, highest divergence risk) →
`translator-concerns` → `rtk-*` → cursor codec crates → `usage-tracking`
(already dep, lowest risk).

---

## 6. Open questions for the owner

1. **max-tokens divergence (blocking).** Three Rust implementations exist:
   `rust/max-tokens` (port of `formats/maxTokens.js`, has `ceiling` param,
   returns number-or-echo), `core/translator/helpers/max_tokens_helper.rs`
   (claims `maxTokensHelper.js` — **that file does not exist in either
   9router copy**; returns `u32`, saturating), and private copies in
   `claude_to_openai.rs:47` / `openai_to_claude.rs:513`. Which JS function
   is authoritative? Is `maxTokensHelper.js` from OmniRoute or a different
   9router revision?
2. **OmniRoute vs 9router authority.** `core/translator/helpers/
   web_tools.rs` and `deepseek_web_tools.rs` claim OmniRoute TS ports;
   `rust/web-tools` and `rust/deepseekwebtools-rs` port 9router JS.
   openproxy's own AGENTS.md says OmniRoute is authoritative for *provider*
   parity — does that extend to translator helpers?
3. **Workspace layout.** Target says `crates/` + `web/` at repo root with
   100% of Rust in `crates/`. Does the existing `rust/` dir become
   `crates/` (rename + regroup into domain/application/infrastructure/
   protocols/interfaces/shared), or does `reference/openproxy`'s `src/`
   migrate into `crates/` while `rust/*` crates are absorbed piecewise?
   `reference/openproxy` is a **separate git repo** — merge, subtree, or
   vendor?
4. **Cross-repo path deps.** `reference/openproxy/Cargo.toml` already
   reaches into `../../rust/*`. If repos stay separate, every consumed
   crate must be vendored (`rust-crate-integration.md` caveat 1). Decide
   per crate.
5. **js-bridge fate.** It is REAL and permanent-until-last-scaffold, but
   under the target architecture the JS-semantics engine should not exist
   at all. Do hybrid crates keep `napi-compat` until the `js/9router`
   wrapper call sites are deleted (GOAL.md one-way migration still
   requires JS integration first), or does the product skip the N-API
   phase entirely since openproxy consumes `port::*` directly?
6. **cases.jsonl relocation.** Plan says move to `tests/fixtures/` per
   crate. Confirm: keep `rust/<crate>/cases.jsonl` in place during
   transition vs bulk-relocate (affects `tests/recorded.rs`
   `include_str!` paths and `rust-anything diff` harnesses).
7. **Stale tracking docs.** `docs/migration/port-map.md` says "1 of 302
   units ported" (predates the corpus); `module-status.md` lacks rows for
   `muse-web-prompt`, `claude-to-openai`, and the newest translator crates
   may be missing spec links. `real-crate-migration.md` inventory says
   "~83 crates" (actual: 89). Update in Phase 0/1.
8. **Partial-port crates.** ~25 crates have `js_only` exports remaining in
   JS. Does "module migrated" require porting the remainder, or is the
   crate "real" for its ported surface with the rest tracked separately?
9. **OBSOLETE candidates.** None found — but `rust/PORT_MAP.md` (stray
   file at `rust/` root) and `deepseekwebtools-rs/src/*.tmp` look like
   leftovers; confirm deletion is safe.
10. **UNVERIFIED crates.** `muse-web-prompt` has a port but no recorded
    cases — run `rust-anything record/diff` before any migration planning.
    `claude-to-openai` is another agent's in-flight work — coordinate
    before touching.

---

## Appendix — verification commands used

- `ls -d rust/*/ | wc -l` → 89 crate dirs (+ `rust/PORT_MAP.md` file).
- `git status --short` → only `?? rust/claude-to-openai/` (responses-stream-helpers committed as `a8bcb20` during audit).
- `grep -l 'js-bridge' rust/*/Cargo.toml` → 87 crates.
- `grep 'napi-compat' rust/*/Cargo.toml` → 6 hybrid crates.
- `find js/9router -name '*axToken*'` → only `formats/maxTokens.js` (+`.orig`); no `helpers/maxTokensHelper.js`.
- `find reference/openproxy/src -type d` / `ls` → module inventory above.
- `grep -rn 'path = ' reference/openproxy/Cargo.toml` → `qoder-cosy`, `usage-tracking` only.
