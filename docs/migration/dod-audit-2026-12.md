# DoD Audit — 2026-12

Audit of remaining distance to `GOAL.md` completion. Read-only; no code
modified, no commits made. Sources: `GOAL.md`, `docs/migration/module-status.md`,
`docs/migration/coverage-gaps.md`, `docs/migration/rust-anything-plan.json`,
`docs/migration/incoming/*.md`, `rust/`, `js/9router/`, `reference/openproxy/`.

## 1. Crate / module status counts

### `docs/migration/module-status.md` (321 table rows)

| Status | Count |
|---|---:|
| `RUST_PASS` (incl. `RUST_PASS (already)`, `(pre-existing)`, `(already — targets ported)`, `PARTIAL→RUST_PASS pending gate`, `RUST_PASS` on chatgpt-web/deepseek-web dirs) | ~152 |
| `PARTIAL` | 106 |
| `BLOCKED` (incl. `BLOCKED → js_only`) | 52 |
| `js_only` | 8 |
| `not-applicable` | 3 |

Interpretation: roughly half of tracked units are `RUST_PASS`. The 106
`PARTIAL` rows are dominated by `src/app/api/**` Next.js route handlers
that recorded 0 cases (all exports `js_only` — `next/server` is
unimportable under plain-node record; many return `Response` objects the
JSON bridge cannot express, see `decisions.md` ADR-0003) plus a handful of
genuinely partial ports (`chatCore` 6-of-N fns, `tagBlocks` gate size
FAIL, `muse-web/prompt` manual-parity only, `commandcode.js` gate hang,
`i18n`, `src/lib/db` `buildCreateTableSql`).

### `docs/migration/incoming/*.md` (329 files, ~235 status rows)

| Status | Count |
|---|---:|
| `RUST_PASS` (+variants) | ~73 |
| `PARTIAL` | 118 |
| `BLOCKED` | 111 |
| `js_only` | 7 |
| `not-applicable` | 6 |

Caveat: incoming fragments use the same table shape but include rows for
units whose module-status row lives elsewhere; counts are approximate
(status cell extracted by column position).

### `docs/migration/coverage-gaps.md` (generated earlier, partially stale)

- Plan: 302 units. At generation time: 63 crates with implemented
  `port.rs`, 90 assessed `js_only`, 149 gaps.
- Post-assessment note (2026-12-04): 102 of the 149 gaps now have
  incoming fragments; ~47 true gaps remain (mostly `src/app/(dashboard)/**`
  pages, `src/app/landing|login|callback`, `src/instrumentation.js`,
  `src/lib/oauth/` leftovers, `cli/hooks/`).
- `rust/` now has **310 crates** with `rust-anything.json` (314 dirs incl.
  non-crate files).
- `rust/PORT_MAP.md` (regenerated 2026-12-03) still reports only **4 of
  308 units** with a Rust port + passing diff — the `rust-anything map`
  tool does not recognize the "converted to real API + napi-compat bridge"
  crates that module-status marks `RUST_PASS`. This is a tooling/metrics
  gap, not necessarily a correctness gap, but it means the machine-checkable
  port-map view badly understates completed work.

## 2. JS business logic still in `js/9router` (not delegated to Rust)

Measured with `wc -l` over `*.js` (excluding `*.orig.js`):

| Area | JS LOC | Delegation state |
|---|---:|---|
| `open-sse/executors/` (incl. `chatgpt-web/`, `deepseek-web/`, `gemini-web/`, `muse-web/`) | ~19,800 | Partial. Only ~12 executor files carry `Rust port:` markers; 163/498 open-sse files reference `rust/` at all. Largest unported executor bodies: `kiro.js` 1219, `qoder.js` 1064, `deepseek-web.js` 1052, `devin-cli.js` 847, `gemini-web.js` 731, `antigravity.js` 698, `muse-web.js` 676, `grok-web.js` 617, `codex.js` 562, `opencode.js` 545, `bedrock.js` 488, `github.js` 434, `default.js` 406, `trae.js` 339. These are HTTP/SSE/protobuf-bound — mostly `js_only` by design until a real Rust runtime exists. |
| `open-sse/services/` | ~11,300 | Many file-level ports are `RUST_PASS` (model/provider/combo-utils/account-fallback/token-refresh pure fns, usage/*). Still JS: stream/state-bound orchestrators — `handleComboChat`/`handleFusionChat`, `peekStreamForContent`/`reconstructStream`, token-refresh dispatch + vertex/retry, `getModelInfoCore`, `getExecutor`-adjacent selection. |
| `open-sse/handlers/` | ~8,060 | `chatCore.js` 544 LOC: 6 pure fns ported (`PARTIAL→RUST_PASS pending gate` — rust-anything 2.1.0 hang in coverage phase), 4 stream handlers + `saveUsageStats` still JS. `fetch/` 328 LOC unported (`handleFetchCore`, Response-bound → BLOCKED). `imageProviders/` adapters js_only. `search/`, `ttsProviders/`, `videoProviders/`, `embeddingProviders/` partially ported. |
| `open-sse/utils/` | ~4,490 | Many utils `RUST_PASS`. Still JS: `streamHandler.js`, `stream.js`, `ollamaTransform.js` (TransformStream), `requestLogger.js`, `bypassHandler.js`, `debugLog.js`, `tagBlocks.js` (PARTIAL — gate size FAIL). |
| `open-sse/translator/` | ~5,040 | Nearly all `request/` (12 files) and `response/` (10 files) translators are `RUST_PASS` as staged ports. Residual: `formats/gemini.js` 601 LOC unported, `formats/claude.js` 444 partial (`prepareClaudeRequest` js_only), `translator/index.js` registry glue, `concerns` residuals (`buildChunk`, `fetchImageAsBase64`, `prefetchRemoteImages`). |
| `open-sse/providers/` | ~8,570 | `registry/` 7,756 LOC = 149 data literals (`js_only`, data-only). `capabilities.js`, `pricing.js`, `thinkingLevels.js`, `models/*` ported `RUST_PASS`; `aggregateComboCapabilities`/`setCatalogSource` js_only. |
| `open-sse/shared/` | ~1,820 | `qoder/*` mostly `RUST_PASS`; `clineAuth`, `zedAuth`, `awsCredentials`, `commandCodeHeaders`, `mimoAccount` ported. Residual: `machineId.js`? (check), assorted small helpers. |
| `open-sse/rtk/` + `transformer/` | ~1,940 | rtk filters/autodetect/systemInject `RUST_PASS`; `headroom.js`/`caveman.js`/`ponytail.js` orchestrators and `transformer/` 546 LOC still JS. |
| `src/sse/` | ~3,690 | `utils/` ported (2 fns). `handlers/` 1,693 LOC (readiness 27) and `services/` 1,461 LOC (readiness 24) — the app-side chat entry, combo expansion, account-selection loop: **still essentially all JS**. This is the biggest app-side backend gap. |
| `src/lib/` | ~17,260 (incl. frontend helpers) | Ported: `auth/`, `db/helpers`, `db/migrations`, `db/schema` partial, `modelCatalog/build`, `oauth/*` (5 subdirs `RUST_PASS`), `headroom` partial, `network`, `src-lib` misc 19 exports, `i18n` (PARTIAL). Still JS: `db/repos/` 1,893 LOC readiness 1, `db/adapters/` 280, `mcp/` 163, `pxpipe/` 323, `updater/` 210, `tunnel/{cloudflare,tailscale,shared}` ~1,570 (assessed js_only), `localDb.js`/`usageDb.js`/`usage.json` IO. |
| `src/mitm/` | ~3,340 | `cert/` 414 js_only (CJS IO), `dns/` partial (TOOL_HOSTS ported, 10 fns js_only), `handlers/` 781 readiness 46, top-level 6 fns `RUST_PASS`. |
| `src/app/api/**` | ~57 gap units | Almost entirely `js_only`/`BLOCKED` Next.js route handlers — `Response`-returning, DB/IO-bound. Per ADR-0003 they need a `{status,headers,body}` contract or stay JS until the Rust backend replaces the Next server. |
| `src/shared/` | ~13,450 | Mostly frontend components (`components/` 8,715 LOC, readiness 0 — UI, out of backend scope). `services/` 745 readiness 52, `constants/` and `utils/` ported `RUST_PASS`. |
| `cli/` | ~7,870 | `hooks/` partial `RUST_PASS` (1 of 7 fns), `commands/` partial (connectTools, xaiVideo), `utils/` `RUST_PASS`. Still JS: `menus/` 2,203, `commands/` remainder 1,257, `cli.js` 847, `tray/` 713, `scripts/` 500. |

Summary: the pure-function surface is largely ported (~150 `RUST_PASS`
units). What remains is dominated by **IO/state/stream-bound code**
(executors, handlers, SSE pipeline, DB repos, route handlers, CLI
interactive UI) that the rust-anything JSON bridge cannot express —
these need either real-Rust reimplementation (GOAL.md directive 4:
crates are still port-format scaffolding) or the `{status,headers,body}`
route contract.

## 3. `reference/openproxy` integration coverage

- `reference/openproxy/Cargo.toml`: **12 path dependencies** into
  `../../rust/*`: `qoder-cosy`, `model-markers`, `commandcode-headers`,
  `codex-tool-schema`, `upstream-headers`, `usage-tracking`,
  `translator-concerns`, `rtk-filters`, `rtk-autodetect`,
  `rtk-system-inject`, `cursor-checksum`, `cursor-protobuf`
  (`napi-compat` feature still required — typed API incomplete).
- vs **310** crates in `rust/` → **~3.9%** of ported units are wired into
  the OpenProxy product. GOAL.md owner directive 2 ("wire the Rust ports
  into the OpenProxy product so the dashboard exercises migrated logic
  end-to-end") is minimally satisfied: only leaf utility/translator crates
  are consumed (`core::translator`, `core::executor::codex`,
  `server::api::chat`, `core::utils::*`); no executor, handler, service,
  or route-level port is integrated.
- js/9router side: ~141 distinct `rust/<crate>` references across
  `src/`, `open-sse/`, `cli/` — the N-API adapter path is broadly wired
  for ported units.

## 4. Top remaining portable-but-unported units by LOC

From `rust-anything-plan.json` (302 units) filtered to backend
(non-`src/app/(dashboard)`, non-`src/shared/components`, non-store)
units not yet `RUST_PASS`, sorted by plan LOC. Note plan LOC is
directory-aggregate; file-level ports inside have reduced real remainder.

| # | Unit | Plan LOC | Exports | Readiness | Note |
|--:|---|---:|---:|---:|---|
| 1 | `open-sse/executors/` | 15,701 | 92 | 0 | Biggest single backend area; ~19.8k JS LOC measured. Mostly network/SSE-bound → real-Rust port needed, not bridge. |
| 2 | `open-sse/executors/chatgpt-web/` | 3,239 | 38 | 0 | 6 crates `RUST_PASS` (adapter, attachments, browserSession, firstParty, imageGenHttp, sentinel, deltaV1, imageSniff); `imageGen.js` 401 LOC + class/state residue remain. |
| 3 | `open-sse/services/` | 6,655 | 0 | blocked | Dir-level; file units mostly ported. Remainder: stream-bound orchestrators (combo chat/fusion, empty-failover stream fns, token-refresh dispatch, model info async). |
| 4 | `open-sse/utils/` | 5,969 | 138 | 0 | Dir-level; ~30 util crates `RUST_PASS`. Remainder: stream/TransformStream/logging/bypass fns (~js_only) + `tagBlocks` PARTIAL. |
| 5 | `open-sse/handlers/` | 2,121 | 18 | 13 | `chatCore` PARTIAL pending gate; `fetch/` BLOCKED (Response contract); image-provider adapter objects js_only. |
| 6 | `open-sse/translator/request/` | 3,249 | 16 | 0 | Dir-level — all 12 request files now have `RUST_PASS` crates; residual is registry glue + `.orig` fallbacks. Effectively done pending real-API conversion. |
| 7 | `src/lib/db/repos/` | 1,893 | 66 | 1 | SQLite repo layer — IO-bound, needs real Rust DB layer (ties to final "no JS backend" DoD). |
| 8 | `src/sse/handlers/` + `src/sse/services/` | 3,154 | 56 | ~25 | App-side chat entry, combo expansion, account-selection loop — core routing behavior still JS. |
| 9 | `open-sse/translator/` + `formats/` + `response/` residual | ~5,400 dir | ~63 | mixed | Request/response dirs done; `formats/gemini.js` 601 LOC unported, `formats/claude.js` partial, index registry glue. |
| 10 | `open-sse/shared/` + `open-sse/shared/qoder/` residual | ~2,400 | ~64 | ~25 | qoder/* mostly `RUST_PASS`; shared/ remainder (machineId, misc helpers) unassessed at file level. |

Also significant but lower LOC / different nature: `cli/` launcher
(~7.9k JS LOC: menus/commands/tray/cli.js — interactive UI, likely stays
JS or becomes a Rust CLI per final architecture), `src/mitm/handlers/`
781 LOC, `src/lib/tunnel/*` ~1.6k (assessed js_only), `src/lib/mcp/`+`pxpipe/`+`updater/` ~700,
`src/app/api/**` ~57 route units (BLOCKED on Response contract / Next.js
dependency — resolves only when Rust backend replaces Next server).

## 5. Distance-to-DoD assessment

GOAL.md DoD requires: all backend behavior in Rust, **no JS backend
business logic**, **no Node/N-API in final product**, OpenProxy UI on
Rust backend, tests green.

Current position:
- Pure-function migration via rust-anything: largely complete (~50% of
  tracked units `RUST_PASS`).
- Crates are still **port-format scaffolding** (`port.rs` JS-semantics
  engine + `index.cjs` N-API) — GOAL.md directive 4 requires conversion
  to idiomatic Rust; only a subset of rows note "converted to real API".
- The dominant remaining mass is IO/stream/UI-bound code that cannot
  cross the JSON bridge — it needs the real-Rust rewrite, which is the
  bulk of remaining effort.
- OpenProxy product integration: 12/310 crates (~4%).
- `PORT_MAP.md`/`rust-anything map` under-reports completions (4/308)
  because converted crates aren't recognized — metrics need fixing or
  the conversion needs to land for the map to be meaningful.
- Known tooling blockers: rust-anything 2.1.0 `gate` hang on large
  corpora (translator-concerns, executors-index, imageProviders);
  `record` impossible for `next/server`-dependent modules.

## 6. Recommended next 3 work fronts

1. **Real-Rust conversion + OpenProxy wiring of already-`RUST_PASS`
   leaf crates.** Convert port-format crates to idiomatic Rust (directive
   4) and grow `reference/openproxy/Cargo.toml` path deps beyond the
   current 12 — prioritize crates on the live request path
   (`translator-concerns`, `usage-tracking`, `rtk-*`, `cursor-*`,
   `qoder-cosy`, `upstream-headers` already in; next: `openai-format`,
   `max-tokens`, `error-utils`, `session-manager`, `sse`,
   `responses-stream-helpers`, `provider-pricing`, `provider-capabilities`,
   `thinking-levels`, `usage/*`). This is the only front that advances
   both "idiomatic Rust" and "wired into OpenProxy" DoD items without
   waiting on the runtime rewrite.

2. **App-side routing core in Rust: `src/sse/` + `open-sse/handlers/` +
   `open-sse/services/` orchestration.** ~13k JS LOC containing the
   chat entry, combo expansion, account-selection loop, and chatCore
   stream handlers — the behavioral heart of the gateway. chatCore is
   `PARTIAL→RUST_PASS pending gate` (tooling hang); the stream handlers
   need the `{status,headers,body}`/streaming contract from
   `decisions.md` ADR-0003. Unblock the gate hang (smaller coverage path
   or rust-anything patch) and design the streaming boundary.

3. **Provider executor layer (`open-sse/executors/`, ~19.8k JS LOC).**
   Largest remaining mass. Sequence by simplicity: pure helpers already
   done → protocol codecs (`cursor-protobuf`, `aws-event-stream`,
   `kiro` EventStream, `commandcode` NDJSON) → per-provider executors
   (kiro 1219, qoder 1064, deepseek-web 1052, devin-cli 847,
   antigravity 698, muse-web 676, grok-web 617, codex 562). These are
   HTTP/SSE-bound and will land as real Rust executors behind the
   existing `ProviderExecutor` trait in `reference/openproxy`, not via
   the bridge — start with the binary-protocol executors where the JS
   is thinnest over already-ported codecs.

### Housekeeping noted during audit

- `rust/PORT_MAP.md` reports 4/308 — regenerate or extend `rust-anything
  map` to recognize napi-compat/real-API crates, else DoD metrics will
  keep understating progress.
- `coverage-gaps.md` is stale (self-declared); its "implemented crates"
  and gap counts predate the latest wave — regenerate manually or via a
  new `rust-anything` command before relying on it.
- `chatCore` row is stuck at `PARTIAL→RUST_PASS pending gate` solely due
  to the rust-anything 2.1.0 coverage-phase hang — same for
  `executors-index` and `imageProviders` gates.
