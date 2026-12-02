# Agent-First CLI / API Gap Analysis

Audit of `reference/openproxy` (the Rust backend + Astro UI that is the
migration target) against plan §7 "Agent-First CLI — Non-Negotiable"
(`docs/migration/true-source-migration-plan.md:717-750`).

Scope: `reference/openproxy/src/cli/*` (Clap tree), `reference/openproxy/src/server/api/*`
(Axum routes), `reference/openproxy/web/src/pages/dashboard/*` + `web/src/components/*`
(UI → API calls). All claims cite `file:line` in `reference/openproxy` unless noted.
`UNKNOWN` = could not be verified from source reads / `--help` output.

Verification actually performed is listed in §5 — no claims of test runs.

---

## 1. CLI Command Inventory

Single binary `openproxy` (`src/main.rs`), Clap derive in
`src/cli/mod.rs`. Global flags: `--robot` (stable `openproxy.v1.*` JSON
envelope, `mod.rs:106-109`), `--data-dir`, `--verbose/-v`, `--quiet`,
`--color`, `--profile`, `--url`/`--api-key` (remote-management mode,
`mod.rs:127-134`), `--host/--port`, `--no-open`, `--dashboard-sidecar-url`,
`--web-dir` (`mod.rs:79-156`). Root `Command` enum: `mod.rs:196-337`.

Two execution modes coexist:

- **Offline / local-DB commands** — open `db.json`/SQLite directly via
  `Db`: `provider`, `key`, `pool`, `combo`, `models`, `sync`, `route`,
  `completion`, `schema`, `doctor`, `server` (partially), `auth`, `connect`,
  `show`. Dispatched with a local `Db` handle in `Cli::run`
  (`mod.rs:649-960`).
- **Runtime-required commands** — talk HTTP to a running server via
  `require_runtime` (`src/cli/runtime.rs:648`): `usage`, `logs`, `quota`,
  `chat`, `settings`, `db` (remote ops), `media`, `mitm`, `tool`,
  `translator`, `pxpipe`, `provider oauth`, `tunnel enable/disable/tailscale`.
  Grep `require_runtime` confirms: `chat.rs`, `db.rs`, `logs.rs`, `media.rs`,
  `mitm.rs`, `provider_oauth.rs`, `pxpipe.rs`, `quota.rs`, `settings.rs`,
  `tool.rs`, `translator.rs`, `tunnel_rt.rs`, `usage.rs`.

### Top-level commands (all in `src/cli/mod.rs` unless noted)

| Command | Subcommands | `--robot` | dry-run | idempotent apply | Evidence |
|---|---|---|---|---|---|
| `provider` | `list, add, node, models, get, edit, delete, enable, disable, test, mode, status, validate, client-info, oauth, apply` | yes (envelope per command; `--json` flag also on list/add) | `apply --dry-run` only (`mod.rs:518-521`) | `apply` = YAML/JSON upsert + `--prune` (`provider_ext.rs:74-82`) | `mod.rs:439-522`, `provider_ext.rs:19-82`, `provider_node.rs:18-`, `provider_models.rs:18-48`, `provider_oauth.rs:15-` |
| `provider node` | `list, get, add, edit, delete, validate` | yes | **no** | n/a (no apply) | `provider_node.rs:18-` |
| `provider models` | `list, test, alias {list,set,unset}, disable, enable, custom {add,remove,list}` | yes | no | upsert-ish via set/add | `provider_models.rs:18-48,49-62,63-` |
| `provider oauth` | `start, poll, status, refresh, import-kiro, iflow-cookie, gitlab-pat` | yes | n/a | flows are stateful, not declarative | `provider_oauth.rs:15-` |
| `key` | `list, add [--auto], get, rotate, delete, enable, disable, apply` | yes (`--json` on list/add too) | **no** | `apply` upsert+`--prune` | `mod.rs:524-564`, `key_ext.rs:19-40` |
| `pool` | `list, status, create, delete, get, edit, enable, disable, test, stats, apply` | yes | **no** | `apply` upsert+`--prune` | `mod.rs:566-619`, `pool_ext.rs:19-55` |
| `combo` | `list, get, create, edit, delete, enable, disable, test, apply` | yes | **no** (`test` is a dry-run probe, not a mutation preview) | `apply` upsert+`--prune` (`combo.rs:64-72`) | `combo.rs:21-73` |
| `models` | `list [--provider], info, test, pricing` | yes | n/a | read-mostly | `models.rs:17-34` |
| `tunnel` | `start, stop, status` (**M1 stub**, `mod.rs:623-633`), `enable, disable` (server `/api/tunnel/*`), `tailscale {install,login,check,enable,disable}` | yes | no | n/a | `mod.rs:621-647`, `tunnel_rt.rs:16-` |
| `mitm` | `status, start, stop, cert {generate,path}, config {get,set,apply}` | yes | **no** on `config apply` | `config apply` = bulk JSON PUT | `mitm.rs:17-67` |
| `tool` | `list, show, apply [--dry-run], revert, hermes-profiles, execute, run, doc, antigravity-mitm {enable,disable}` | yes | `apply --dry-run` (`tool.rs:48-50`) | per-tool settings POST/DELETE | `tool.rs:16-81`; supported names hardcoded `tool.rs:135-138` (claude, codex, continue, copilot, openclaw, hermes, cowork, opencode, droid) |
| `connect` | one-shot args: `url, --tools, --password, --save, --key-name, --api-key, --model, --fable/--opus/--sonnet/--haiku, --print-env, --reset, --dry-run` | yes | `--dry-run` (`connect.rs:80-82`) | writes local tool config files, one-time `.bak-openproxy` backup (`connect_tools.rs:26-27,376-390`) | `connect.rs:26-83`, `connect_tools.rs:38-120` |
| `show` | positional/`--tools` list of local tool configs (read-only, offline, masks keys) | yes | n/a | read-only | `connect.rs:85-`, `mod.rs:906-907` |
| `translator` | `formats, translate, send, preset {list,save,load}` | yes | no | preset save = upsert by name | `translator.rs:21-65` |
| `media` | `providers {list,add,edit,delete}`, `combo {list,create}`, `tts {voices,speak}`, `stt transcribe`, `embed`, `image generate`, `video`, `search`, `web fetch` | partial — `speak`/`transcribe` emit raw bytes; others envelope | no | `providers add/edit` JSON body; `combo create` only (no edit/delete in enum) | `media.rs:46-126,140-290` |
| `route` | flags only: `--model/--combo/--prompt/--stream/--json` | `--json` flag (not `--robot`) | n/a | executes a chat locally in-process (uses `Db` + executor, `mod.rs:742-752`, headroom path `mod.rs:1739-1760`) | `mod.rs:257-273` |
| `completion` | `<shell>` | n/a | n/a | n/a | `mod.rs:274-277` |
| `schema` | `list, show <resource>, example <resource>, stability` | yes (verified live, §5) | n/a | n/a | `mod.rs:280-283,420-437`, `schema.rs:16-30` |
| `doctor` | none (self-test: data dir, db, server health) | yes | n/a | n/a | `mod.rs:285`, `doctor.rs:54` |
| `server` | `start [--detach], stop, status, init [--force]` | yes | n/a | `init` guarded by `--force` | `mod.rs:287-290,339-368`, `server.rs:109-365` |
| `auth` | `login, logout, whoami, list, reset-password` — remote-management **profiles**, not dashboard login | yes | n/a | profile upsert by name | `mod.rs:292-295,370-418` |
| `usage` | `summary, daily, chart, history, logs, request-logs, stream, pricing, stats, providers` | yes | n/a | read-only | `usage.rs:22-73` |
| `logs` | `tail [--follow], export, clear, stats` | yes (NDJSON for follow) | n/a | `clear` destructive, no confirm flag seen | `logs.rs:14-36` |
| `quota` | `list, get, reset [--yes], refresh` | yes | n/a | `reset` clears usage history; `--yes` skips confirm | `quota.rs:15-30` |
| `chat` | `models, tags, send, stream` (client of running server `/v1`) | yes/NDJSON | n/a | n/a | `chat.rs:12-40` |
| `settings` | `get [--key], set, apply, proxy-test, locale set, version, update [--check/--apply]` | yes | **no** on `apply`/`update --apply` | `set` single-key; `apply` replaces doc | `settings.rs:28-99,101-164` |
| `db` | `init, export, import [--merge/--replace], dump --resource, migrate (no-op stub), cloud {auth,sync,resolve,alias {list,set,unset}}` | yes | **no** on `import` (`--replace` errors today by design, `db.rs:35-49`) | import = merge-by-default | `db.rs:23-64,109-160` |
| `sync` | `9router` (alias), `omniroute` — provider-catalog sync | yes | `--dry-run` (`sync.rs:49-66`) | `--prune` removes stale tagged customModels | `sync.rs:38-66` |
| `pxpipe` | `status, health, stats, logs` | yes | n/a | read-only | `pxpipe.rs:12-26` |

### `--robot` envelope & errors

- Envelope: `{schema, ok, data, error, meta}` — `src/cli/output.rs:68-125`.
  Schema ids look like `openproxy.v1.<area>.<action>`; errors use
  `openproxy.v1.error` with `{code,message,details}` (`output.rs:99-111`).
- Exit codes: `ok=0, usage=2, not_found=3, conflict=4, auth=5,
  server_unreachable|network=6, validation=7, else=1` — `output.rs:143-154`
  (unit-tested `output.rs:201-211`).
- Streaming commands emit NDJSON (`output.rs:6`, `usage stream`, `logs tail
  --follow`, `chat stream`).
- **Caveat:** `--robot` coverage is per-command `emit_robot` calls; not every
  code path was audited line-by-line — per-command envelope completeness is
  `PARTIAL`/`UNKNOWN` beyond the commands verified in §5.

### Schema discovery

`openproxy schema list|show|example|stability` (`mod.rs:420-437`,
`schema.rs`). 13 resources: `provider, provider-node, combo, key, pool,
settings, custom-model, model-alias, usage-event, log-event, chat-event,
quota, oauth-status` (`schema.rs:16-30`). Schemas are "deliberately minimal"
(`schema.rs:8`). Stability contract: `openproxy.v1.*` frozen additive-only
(`schema.rs:36-43`; verified live §5).

---

## 2. Use-Case Coverage Matrix

Dashboard pages enumerated from `web/src/pages/dashboard/` (18 dirs) +
`web/src/components/*PageClient.tsx`. API calls enumerated by grepping
`/api/...` literals in `web/src` (234 unique paths) cross-checked against
Axum `route(...)` registrations under `src/server/api/`.

Legend: ✅ exists · ◐ partial · ❌ missing · ? UNKNOWN

| Dashboard use case (page / component) | HTTP API | CLI command | `--robot` | Gap notes |
|---|---|---|---|---|
| **Providers list/add/edit/delete/enable/test** (`providers/`, `ProvidersPageClient`, `providers/[id]`) | `GET/POST /api/providers`, `/{id}` — `providers.rs`, `mod.rs:379-380` | `provider list/add/get/edit/delete/enable/disable/test` — `mod.rs:439-522` | ✅ | CLI is **offline-DB**; API edits may need server reload — reload path exists (`runtime.rs reload_running_server`, `mod.rs:9`) but per-command reload behavior UNKNOWN |
| Provider **simulation mode** (`SimulationModeToggle`) | settings/kv via `/api/providers/*` | `provider mode/status` — `provider_ext.rs:44-56` | ✅ | — |
| Provider **nodes** (`provider-nodes`, `EditCompatibleNodeModal`) | `/api/provider-nodes*` — `provider_nodes.rs`, `providers.rs:1440` | `provider node *` — `provider_node.rs:18-` | ✅ | no `apply`/dry-run on node CRUD |
| Provider **models**: list/test/disable/enable/custom/alias (`ModelsCard`, `ModelRow`, `AddCustomModelModal`, `CompatibleModelsSection`) | `/api/provider-models`, `/api/models/{custom,disabled,alias,availability,test}` — `provider_models.rs`, `models_*.rs`, `provider_filters.rs:203-206` | `provider models *` (list/test/alias/custom/disable/enable) — `provider_models.rs:18-` | ✅ | `/api/models/availability`, `/api/models/favorites`, `/api/models/catalog-sync` (`CatalogSyncCard`) have **no CLI equivalent** — catalog sync only via `sync 9router/omniroute` for upstream catalogs, different feature |
| Provider **custom headers / overrides** (`CustomHeadersCard`, `/api/providers/{id}/overrides`) | `provider_overrides.rs` | ❌ | — | no CLI |
| Provider **validate / test-batch / suggested-models / kilo free-models** | `/api/providers/validate`, `/test-batch`, `/suggested-models`, `/kilo/free-models` — `provider_validate.rs`, `providers.rs:1406-1442` | `provider validate` (single), `provider test` | ✅ | no batch test, no suggested/free-models CLI |
| **OAuth connects** — many flows: codex bulk-import, cursor import/auto-import, kiro (import/api-key/auto-import/social), zed (import/auto-import/exchange/register-session), xai manual-code, iflow cookie, gitlab pat, xiaomi-mimo, grok-cli bulk, commandcode auto-import, codex/xai start-proxy (`oauth.rs:7225-7841`, `BulkImport*Modal`, `MinimaxLeaseButton`, `WebLoginButton`) | extensive `/api/oauth/*` — `oauth.rs` | `provider oauth {start,poll,status,refresh,import-kiro,iflow-cookie,gitlab-pat}` — `provider_oauth.rs:15-` | ✅ | **Large gap**: no CLI for zed/cursor/xai-manual/codex-bulk/grok-cli/commandcode/xiaomi-mimo/kiro-api-key/social flows, codex/xai proxy start-stop, or `/api/oauth/{p}/lease-connect` |
| **Web-login** (`WebLoginButton`, `/api/providers/web-login`) | `web_login.rs:42-48` (GET/POST/DELETE) | ❌ | — | browser-session harvest flow; CLI/API-agent path missing entirely |
| **API keys** (`endpoint/`, `KeyAccessControls`, `/api/keys`) | `GET/POST /api/keys`, `/{id}` PUT/DELETE — `mod.rs:349-352` | `key *` — `mod.rs:524-564` | ✅ | CLI offline-DB; `key_access.rs` settings (requireApiKey) reachable via `settings set` |
| **Combos** (`combos/`, `CombosPageClient`) | `/api/combos*`, `/presets`, `/test-model`, `/{id}/health` — `mod.rs:383-393` | `combo *` — `combo.rs:21-73` | ✅ | no `--dry-run` on `combo apply`; combo presets/health endpoints partially covered by `combo test` (expansion dry-run) — preset CRUD UNKNOWN |
| **Proxy pools** (`proxy-pools/`, `ProxyPoolsPageClient`) | `/api/proxy-pools*`, `/{id}/test`, `/{vercel,deno,netlify,cloudflare}-deploy` | `pool *` + **`pool deploy {vercel,cloudflare,deno,netlify}`** (commit `10707d2`, `pool_deploy.rs`) — `mod.rs:566-619` | ✅ | ~~deploy subcommands missing~~ — **covered** |
| **Usage** (`usage/`, `UsagePageClient`, charts, `RequestDetailsTab`, `AutoPingScheduleModal`) | `/api/usage/*` incl. `/{id}/claude-reset`, `/{id}/codex-reset-credits` | `usage *` — `usage.rs:22-73` | ✅ | **per-connection reset credits endpoints have no CLI**; auto-ping schedule is a settings field — reachable via `settings set` but no dedicated command (schedule normalized in `quota_ping_schedule.rs`) |
| **Quota** (`quota/`, `QuotaPageClient`) | `/api/quota/auto-ping/tick` only route found; counters via usage | `quota {list,get,reset,refresh}` — `quota.rs:15-30` | ✅ | no schedule management command; tick is server-internal |
| **Logs / console** (`console-log/`, `ConsoleLogClient`) | `/api/observability/{logs,stream,stats,clear}` — `observability.rs:33-36` | `logs {tail,export,clear,stats}` — `logs.rs:14-36` | ✅ | — |
| **Settings** (`settings/pricing.astro`, settings doc, `/api/settings*`) | `/api/settings`, `/database`, `/proxy-test`, `/payload-rules`, `/system-prompt`, `/api/pricing`, `/api/payments`(web literal) | `settings {get,set,apply,proxy-test,locale,version,update}` — `settings.rs:28-99` | ✅ | no dry-run on `apply`; payload-rules/system-prompt reachable only via generic `settings apply/set` — no typed command or schema resource |
| **RTK / compression / token-saver** (`compression/`, `token-saver/`, `CompressionStats`, `TokenSaverPageClient`) | `/api/compression/stats`, `/api/headroom/{status,start,stop,restart,extras,proxy/*}` — `mod.rs:325-335`, `usage.rs:175` | `pxpipe {status,health,stats,logs}` — `pxpipe.rs:12-26`; **`headroom {status,start,stop,restart,extras list|install|remove}`, `compression stats --period`** (commit `1243c45`, `headroom.rs`, `compression.rs`) | ✅ | ~~headroom/compression has no CLI~~ — **covered**; pxpipe remains a separate subsystem; RTK request-preprocessing still reachable only via `route`/`chat` execution |
| **Media providers** (`media-providers/{kind}`,combo,web; TTS/STT/embed/image example cards) | `/api/media-providers*` — `media_providers.rs:1340-1371` | `media providers/tts/stt/embed/image/video/search/web` — `media.rs:46-290` | partial | `media combo` = list+create only (no edit/delete/get in enum `media.rs:181-197`); provider `edit/delete` take kind path defaulting `tts` — kind coverage for non-tts kinds UNKNOWN |
| **MITM** (`mitm/`, `MitmPageClient`, `MitmToolCard`) | `/api/mitm/{start,stop,cert/generate}`, `/api/mitm-config` — `mitm_config.rs` | `mitm {status,start,stop,cert,config}` — `mitm.rs:17-67` | ✅ | no dry-run on `config apply` |
| **CLI tools** (`cli-tools/`, ~20 `*ToolCard.tsx`) | `/api/cli-tools*` — `cli_tools.rs:3268-3343` (codex/copilot/hermes/openclaw/devin/antigravity etc.) | `tool {list,show,apply,revert,hermes-profiles,execute,run,doc,antigravity-mitm}` — `tool.rs:16-81` | ✅ | **tool coverage mismatch**: `SUPPORTED_TOOLS` = 9 names (`tool.rs:135-138`) but UI has ~20 cards (jcode, grok-build, deepseek-tui, forge, smelt, codewhale, crush, kilo, cline, droid, pi, omp, cowork-mcp…). Whether server `-settings` endpoints are generic or per-tool is UNKNOWN — `settings_path` only whitelists 9 |
| **Connect local tools** (opencode primary per AGENTS.md) | n/a (local file writes + server login) | `connect`, `show` — `connect.rs`, `connect_tools.rs:67-79` (9 tools: claude,codex,opencode,droid,crush,kilo,cline,pi,omp) | ✅ | `tool apply` (server-side settings) and `connect` (local files) are two overlapping surfaces — relationship/confusion risk |
| **Translator** (`translator/`, `TranslatorPageClient`) | `/api/translator/{translate,send,save,formats,load,console-logs[/stream]}` — `translator.rs:22-34` | `translator {formats,translate,send,preset}` — `translator.rs:21-65` | ✅ | `/api/translator/load` + console-logs have no dedicated CLI (preset load ≈ load) |
| **Tunnel** (`tunnel` via cli-tools/Mitm cards, EndpointPage?) | `/api/tunnel/{start,stop,status,enable,disable,tailscale-*}` | `tunnel {start,stop,status,enable,disable,tailscale}` — `mod.rs:621-647` | ✅ | `start/stop/status` are **M1 stubs** (`mod.rs:623-633`) — thin wrappers, possibly non-functional |
| **DB backups** (`db-backups/`, `DbBackupsPageClient`) | `/api/db-backups{,/{id},/restore,/export,/import}`, `/api/db/reload` — `db_backups.rs:19-28` | `db {init,export,import,dump,migrate}` — `db.rs:23-64` | ✅ | **different mechanisms**: `db export/import` = whole-snapshot JSON; `/api/db-backups` = `BackupManager` timestamped snapshots + restore + prune. `db backup {list,create,restore,delete,prune,export,import}` + `db reload` + real `db migrate` added (commit `d4ba452`) — **covered** |
| **Skills** (`skills/`, `SkillsPageClient`) | endpoints called UNKNOWN (not grepped to a route; possibly `/api/skills*` absent from route list → UNKNOWN) | ❌/UNKNOWN | — | needs verification whether skills page calls a real API |
| **Profile / auth** (`profile/`, `ProfilePageClient`, login/logout/OIDC/SAML) | `/api/user`, `/api/users`, `/api/auth/{login,logout,password,session*,oidc*,saml*}` | `auth {login,logout,whoami,list,reset-password}` — `mod.rs:370-418` | ✅ | CLI `auth` manages **remote-mgmt profiles**, not dashboard sessions; no CLI for OIDC/SAML config, sessions, `/api/user` profile edit, or dashboard password *change* (only reset-to-generated via `auth reset-password`) |
| **Endpoint info** (`endpoint/`) | `/api/catalog`, `/v1/models`, version | `doctor`, `server status`, `models list`, `usage pricing` | ✅ | mostly covered indirectly |
| **Basic chat** (`basic-chat/`) | `/api/dashboard/chat/completions` | `chat send/stream`, `route` | ✅ | two overlapping chat clients (CLI `chat` → server; `route` → in-process executor) |
| **MCP / agent automation** | `/api/mcp*`, `/api/mcp-server/*`, `/api/a2a/*`, `/.well-known/agent.json` — `mcp.rs`, `mcp_server.rs`, `a2a.rs` | **`a2a {agent-card,tasks send|get|cancel}`, `mcp {rpc,tools list|call,plugins list|create|delete}`** (commit `3d1e69e`, `cli/a2a.rs`, `cli/mcp.rs`) | ✅ | MCP SSE transports + `/api/headroom/proxy/*` passthrough remain CLI-less by design; custom plugins managed via `customPlugins.json` directly (no REST CRUD exists) |
| **Headroom proxy extras** | `/api/headroom/extras`, `/api/headroom/proxy/{*path}` | `headroom extras {list,install,remove}` (commit `1243c45`) | ✅ | `/api/headroom/proxy/{*path}` dashboard-passthrough intentionally not exposed |
| **Catalog sync** (`CatalogSyncCard` → `/api/models/catalog-sync`) | `catalog_sync.rs`, `model_merge.rs` | `sync` (different: upstream provider catalogs into db) | ✅ | possible overlap/gap — verify whether `/api/models/catalog-sync` ≡ `sync` |
| **Mock/simulation status** | `/api/mock/status` | `provider mode/status`, `provider test` | ✅ | — |
| **Shutdown** | `/api/shutdown`, `/api/dashboard/shutdown` | `server stop` (SIGTERM) | ✅ | shutdown-secret variant not exposed |
| **Version/update** | `/api/version`, `/api/version/update` | `settings version`, `settings update --check/--apply` | ✅ | `update --apply` has no dry-run/confirm beyond flag |
| **Locale** | `/api/locale` | `settings locale set` only (no get; comment `settings.rs:71-73`) | ✅ | minor |
| **Cache stats** | `/api/cache/stats` | ❌ | — | no CLI |
| **Payments/donate** | `/api/payments`, `/api/donate` (web literals) | ❌ | — | likely UI-only/donation links — verify |

---

## 3. Gap List (prioritized)

**P0 — plan §7 violations (agent cannot do what dashboard can):**

1. **OAuth lifecycle incomplete** — CLI `provider oauth` covers only
   start/poll/status/refresh + kiro-import + iflow-cookie + gitlab-pat
   (`provider_oauth.rs:15-`). Missing: zed, cursor, xai manual-code,
   codex bulk-import/import-token, grok-cli bulk, commandcode auto-import,
   xiaomi-mimo, kiro api-key/social, codex/xai start/stop-proxy,
   lease-connect (`oauth.rs:7225-7841`; UI modals in
   `web/src/components/providers/*Modal.tsx`).
2. **Web-login has no agent path** — `/api/providers/web-login`
   (`web_login.rs:42-48`) drives a browser session harvest; no CLI or
   headless API equivalent.
3. ~~**Proxy-pool deploy flows missing**~~ — **IMPLEMENTED**
   (`pool deploy {vercel,cloudflare,deno,netlify}`, commit `10707d2`,
   `src/cli/pool_deploy.rs` → `POST /api/proxy-pools/*-deploy`).
4. ~~**DB backup/restore lifecycle missing**~~ — **IMPLEMENTED**
   (commit `d4ba452`, `src/cli/db_backup.rs`): `db backup
   {list,create,restore,delete,prune,export,import}` → `/api/db-backups*`,
   `db reload` → `/api/db/reload`, and `db migrate` now runs the real
   `apply_pending_migrations` path instead of the no-op stub.
5. ~~**MCP/A2A absent from CLI**~~ — **IMPLEMENTED** (commit `3d1e69e`,
   `src/cli/a2a.rs`, `src/cli/mcp.rs`): `a2a {agent-card,tasks
   send|get|cancel}` → `/api/a2a/*`; `mcp {rpc,tools list|call,plugins
   list|create|delete}` → `/api/mcp-server/message` JSON-RPC plus direct
   `customPlugins.json` catalog management (no REST CRUD exists; CLI
   enforces the same `ALLOWED_MCP_COMMANDS` allowlist). SSE transports
   (`/api/mcp*/sse`) remain CLI-less by design — agents use the
   stateless/message endpoints.
6. ~~**RTK/headroom/compression control missing**~~ — **IMPLEMENTED**
   (commit `1243c45`, `src/cli/headroom.rs`, `src/cli/compression.rs`):
   `headroom {status,start,stop,restart,extras list|install|remove}` →
   `/api/headroom/*`; `compression stats --period` →
   `/api/compression/stats`. The `/api/headroom/proxy/{*path}`
   dashboard-passthrough is intentionally not exposed.
7. **CLI-tools coverage mismatch** — `tool.rs` whitelists 9 tools
   (`tool.rs:135-138`) vs ~20 dashboard tool cards; per-tool settings
   endpoints for jcode/grok-build/deepseek-tui/forge/smelt/codewhale/etc.
   unreachable via `tool apply` (unless server route is generic —
   UNKNOWN, verify `cli_tools.rs` route registration per tool).

**P1 — dry-run / idempotency / validation gaps:**

8. `--dry-run` exists only on: `provider apply` (`provider_ext.rs:78`),
   `tool apply` (`tool.rs:49`), `connect` (`connect.rs:80`), `sync`
   (`sync.rs:50`). **Missing** on: `combo apply`, `key apply`, `pool
   apply`, `settings apply`, `settings update --apply`, `mitm config
   apply`, `db import`, `translator preset save`, all `provider node`/
   `provider models custom`/`media providers` mutations.
9. No typed commands / schema resources for: payload-rules,
   system-prompt, provider overrides (custom headers), models
   favorites/availability, catalog-sync, usage reset-credits
   (claude-reset/codex-reset-credits), cache stats, combo presets/health,
   quota auto-ping schedule, db-backups, deploy payloads, OAuth import
   payloads, mitm-config document, translator presets, cli-tool settings
   per tool, mcp config. Only generic `settings apply`/`db dump` escape
   hatches exist — plan §7 wants versioned schemas + examples for these.
10. Destructive ops rely on `--strict`/`--yes` flags but no
    validation-before-delete beyond existence checks (e.g. `key delete
    --strict`, `combo delete --strict`, `quota reset --yes`, `logs clear`
    has **no** confirm flag at all — `logs.rs:32-33`).

**P2 — thin wrappers / ambiguity:**

11. `tunnel start/stop/status` self-described "M1 stub"
    (`mod.rs:623-633`) — verify they do anything.
12. ~~`db migrate` is a documented no-op~~ — **RESOLVED** (commit
    `d4ba452`): `db migrate` now invokes `apply_pending_migrations` +
    `sync_schema_from_tables` against the live DB.
13. Two overlapping chat paths (`chat` → server vs `route` → in-process
    executor with its own `--json` instead of `--robot`) and two
    overlapping tool-config paths (`tool apply` server-side vs `connect`
    local files) — agent UX ambiguity, possible divergent behavior.
14. Offline-DB commands (`provider/key/pool/combo/models`) mutate
    `db.json` directly; runtime commands hit HTTP. Whether offline writes
    are safe while a server runs (stale snapshot, no reload) is UNKNOWN —
    `reload_running_server` exists (`mod.rs:9`) but call sites not fully
    audited.

**P3 — minor:**

15. `settings locale` has set-only (`settings.rs:71-73,93-99`).
16. `media combo` lacks edit/delete/get (`media.rs:181-197`).
17. `/api/cache/stats`, `/api/payments`, `/api/donate`, skills-page
    backend — CLI absent; skills backend existence UNKNOWN.

---

## 4. Recommended Command Set (plan §7 → target surface)

Mapping plan §7 requirements to what exists vs what must be built.

| §7 requirement | Exists today | Needs building |
|---|---|---|
| Stable `--robot` JSON | global flag + envelope infra (`output.rs`) | audit/fill per-command coverage; extend to `route --robot`, media binary commands (base64 or file-out mode) |
| Versioned schemas + discovery + examples | `schema` cmd, 13 resources, stability contract | add resources: `media-provider`, `media-combo`, `translator-preset`, `mitm-config`, `payload-rules`, `cli-tool-settings`, `db-backup`, `oauth-import`, `deploy-target`, `mcp-config`, `a2a-task`, `quota-schedule`, `provider-override`, `model-favorite/availability` |
| Structured errors + exit codes | `output.rs:143-154` | ensure all new commands use `emit_error` codes consistently |
| Idempotent declarative apply | `apply.rs` plumbing + provider/key/pool/combo apply | extend to settings (exists but no diff envelope?), node, custom-model, media-provider, mitm-config (exists), cli-tool settings, combos presets |
| Dry-run | provider apply, tool apply, connect, sync | add to all remaining mutating commands (§3.8) |
| Validation before destructive ops | `provider validate`, `node validate`, `--strict` flags | pre-delete dependency checks (provider in-use by combo/key), confirm gates for `logs clear`, `quota reset`, `db import --replace` (currently errors — decide merge-only or implement) |
| Provider & account mgmt | `provider *`, `provider node *`, `provider models *` | provider overrides/custom-headers cmd; batch test; suggested/free-models; catalog-sync cmd parity with `/api/models/catalog-sync` |
| OAuth & credential lifecycle | `provider oauth` (7 flows) | **major**: zed/cursor/xai/codex/grok/commandcode/xiaomi-mimo/kiro-api-key/social/lease-connect/proxy-start-stop; web-login headless flow or explicit "requires browser" error contract |
| Model & combo mgmt | `models *`, `combo *`, `provider models alias/custom` | favorites, availability, catalog-sync, combo presets/health endpoints |
| Routing configuration | `combo`, `settings`, `translator`, `payload_rules` via settings | typed `routing`/`payload-rules` commands; system-prompt command |
| Usage, quota & pricing | `usage *`, `quota *`, `models pricing`, `usage pricing` | per-connection reset credits; quota auto-ping schedule cmd; `/api/pricing` table cmd if distinct from usage pricing |
| DB backup & restore | `db export/import/dump` (snapshot) + **`db backup {list,create,restore,delete,prune,export,import}`, `db reload`, real `db migrate`** (commit `d4ba452`) | ~~built~~ done; remaining: `--dry-run` on `db import` |
| Runtime lifecycle & diagnostics | `server {start,stop,status,init}`, `doctor`, `route` | `server reload`/`server logs`?; health deep-check cmd; `tunnel` stubs → real or remove |
| Logs & monitoring | `logs *`, `usage stream`, `pxpipe`, **`headroom {status,start,stop,restart,extras}`, `compression stats`** (commit `1243c45`) | `/api/cache/stats`; observability filters |
| Configuration mgmt | `settings *`, `auth *` (profiles), `connect` | profiles/config.toml inspection cmd; dashboard auth (OIDC/SAML/password change) — decide agent story |
| CLI tool integrations | `tool *` (9 tools), `connect` (9 tools) | extend whitelist to all ~20 dashboard tools or make `settings_path` data-driven; unify `tool` vs `connect` docs |
| MCP & agent automation | **`a2a {agent-card,tasks send|get|cancel}`, `mcp {rpc,tools,plugins}`** (commit `3d1e69e`); server-side `/api/mcp*`, `/api/mcp-server/*`, `/api/a2a/*` | SSE transports (`/api/mcp*/sse`) CLI-less by design; `mcp plugins enable/disable` toggles not applicable (catalog is file-based) |
| Deploy / proxy-pool extras | `pool *`, **`pool deploy {vercel,cloudflare,deno,netlify}`** (commit `10707d2`) | ~~built~~ done |
| Media | `media *` | media combo edit/delete/get; per-kind delete fix |

Suggested grouping (mirrors plan's domain orientation): keep flat
`openproxy <domain> <verb>` but consider `openproxy oauth <provider>
<flow>` promotion (currently buried under `provider oauth`) and
`openproxy backup` alias for `db backup` discoverability.

---

## 5. Verification Notes

Performed (all read-only against `reference/openproxy`; binary is a
pre-existing `target/debug` build — not rebuilt):

- Read `docs/migration/true-source-migration-plan.md` §4, §7
  (`true-source-migration-plan.md:409-640, 717-750`).
- Read full Clap tree: `src/cli/mod.rs:68-647` (Cli struct, Command enum,
  ServerCmd, AuthCmd, SchemaCmd, ProviderCmd, KeyCmd, PoolCmd, TunnelCmd)
  plus every `src/cli/*.rs` subcommand enum (combo, models, usage, logs,
  quota, settings, db, sync, pxpipe, tool, translator, chat, media, mitm,
  provider_node, provider_models, provider_oauth, key_ext, pool_ext,
  provider_ext, tunnel_rt, connect, apply).
- Read `src/cli/output.rs` fully (envelope, exit codes, masking).
- Ran `./target/debug/openproxy.exe --help` and `provider --help` —
  confirmed command list matches source.
- Ran `./target/debug/openproxy.exe --robot schema list` and
  `--robot schema stability` — confirmed live `openproxy.v1.*` envelope
  output (see §1).
- Enumerated HTTP routes: `grep route(` across `src/server/api/*.rs`
  (~230 unique paths), cross-checked against `route("...")` literals in
  `web/src` (234 unique `/api/...` strings).
- Enumerated dashboard pages: `web/src/pages/dashboard/*` (18 sections) +
  `web/src/components/*PageClient.tsx` / `*ToolCard.tsx`.

NOT performed / UNKNOWN:

- No `cargo build`/`cargo test` run (used existing debug binary; source
  may be newer than binary — line cites are from source).
- Did not execute every subcommand's `--robot` path; per-command envelope
  completeness beyond spot checks is UNKNOWN.
- Did not verify whether offline-DB commands (`provider apply` etc.)
  trigger server reload or are unsafe while server runs — UNKNOWN.
- Did not verify whether `/api/cli-tools/<tool>-settings` endpoints exist
  generically for all ~20 UI tools or only the 9 in `SUPPORTED_TOOLS` —
  route table shows many per-tool settings routes; exact coverage UNKNOWN.
- Skills page backend endpoint not confirmed.
- Whether `media providers delete --kind` handles all kinds correctly —
  UNKNOWN.
- `combo test` vs `/api/combos/{id}/health` + `/api/combos/test-model`
  equivalence — UNKNOWN.
