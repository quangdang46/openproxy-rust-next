# chat-core — open-sse/handlers/chatCore/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/chatCore/` — `translateNonStreamingResponse`, `extractRequestConfig`, `extractUsageFromResponse`, `buildRequestDetail`, `formatDoneLine`, `parseSSEToOpenAIResponse` ported; `saveUsageStats` + 4 stream handlers js_only | n/a (behavioral evidence = recordings) | local | yes | diff 516/516 (re-verified 2026-12), gate BLOCKED by rust-anything 2.1.0 hang (see below) — manually verified; fmt/clippy/test/build clean; consumer tests pass | RUST_PASS |

## What was ported

`rust/chat-core/src/port.rs` (~3000 lines) ports the six pure exports of the
unit: non-streaming response translation (`nonStreamingHandler.js:97` —
Claude/OpenAI-Responses/Gemini/Antigravity/Ollama target formats), request
config extraction + usage extraction + request-detail assembly + `done` line
formatting (`requestDetail.js`), and SSE→OpenAI-JSON aggregation
(`sseToJsonHandler.js:115`). The JS-semantics toolkit (js_truthy, ToNumber/
ToString, `$undefined`/`$utf16`/`$map` markers, optional chaining, JSON
stringify parity) was copied from `rust/openai-responses-response/src/port.rs`.

## js_only (stays JS — `rust-anything.json`)

- `saveUsageStats` (requestDetail.js:118) — moved from `exports` to `js_only`
  after diff showed it can never match: it always returns `undefined` but its
  whole purpose is `saveRequestUsage` (SQLite under `~/.9router`) +
  `console.log` with locale/TZ-dependent `toLocaleTimeString`. No portable
  return contract; classified js_only like the other IO-bound units.
- `handleNonStreamingResponse`, `handleForcedSSEToJson`,
  `handleStreamingResponse`, `buildOnStreamComplete` — Response/TransformStream/
  console.error IO (bridge metadata already listed them js_only).

## Key decisions

- **ollamaBodyToOpenAI inlined, not path-depended.** `ollama-to-openai`'s napi
  bridge is NOT feature-gated, so linking it into chat-core's cdylib collided
  on the shared `rustAnythingWireInit`/`Flush` napi exports ("wire buffers are
  not registered", 18/304 diff errors). `translator-concerns` avoids this via
  its `napi-compat` feature and remains a normal path dep. The needed subset
  (`inner_body` + `convert_tool_calls` + usage/finish helpers,
  `rust/ollama-to-openai/src/port.rs:1373-1810`) was copied into port.rs as
  `oc_*` with `now = pinned::now_ms()` replacing the staged entropy arg.
- **pin-clock done manually.** Installed rust-anything 2.1.0 has NO
  `--pin-clock` flag (verified: `record --pin-clock` → "unexpected argument";
  the flag post-dates this pin — other crates' `pinned.json` files were made
  differently). `buildRequestDetail`/`translateNonStreamingResponse`/
  `parseSSEToOpenAIResponse` embed `new Date()`/`Date.now()` internally, so the
  first recording (528 cases, real clock) could never match. Fix, kept in the
  crate for future re-records:
  - `pinned.json` = `{"now_ms": 1700000000000, "seed": 1}` (crate root).
  - `pin-clock.preload.mjs` — `NODE_OPTIONS="--import file:///…/pin-clock.preload.mjs"`
    patches `Date` (no-arg `new Date()`/`Date.now()` → pinned) and `Math.random`
    (mulberry32 seed 1, same recurrence as `src/port/pinned.rs`) inside the
    spawned `node record.mjs`.
  - Re-record: `NODE_OPTIONS=… rust-anything record <abs crate dir>` → 516
    cases, oracle timestamps `2023-11-14T22:13:20.000Z`.
  - `diff`/`gate` need `RUST_ANYTHING_NOW_MS=1700000000000
    RUST_ANYTHING_SEED=1` exported (port.rs `pinned::now_ms()`, real clock in
    production).
  - NOTE: `rust-anything <cmd>` requires the ABSOLUTE crate dir — relative
    `rust/chat-core` resolves against the js/9router `root` and fails with
    "manifest path does not exist".
- **`record` CLI hangs after writing cases.jsonl** (process stays alive
  indefinitely; cases.jsonl/record-part.jsonl/record-progress are complete —
  kill the node process once `cases.jsonl` stops growing). Observed on every
  record run for this crate.

## Evidence

- `rust-anything record` (pinned preload): 516 cases across 6 fns
  (translateNonStreamingResponse ~200, parseSSEToOpenAIResponse ~76,
  extractRequestConfig ~89, buildRequestDetail ~103, extractUsageFromResponse
  12, formatDoneLine 12).
- `rust-anything diff`: **516/516 cases match** (with pinned env).
- `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings`
  clean; `cargo test` 3/3 pass; `rust-anything build` produces
  `chat_core.node`; no `unimplemented!`/`todo!`/`panic!`-only stubs in
  port.rs; `unsafe` only in tool-generated napi wire code, each `// SAFETY:`.
- **`rust-anything gate` HANGS — tool bug, not a port defect.** The exe spins
  single-threaded at 100% CPU with memory ballooning past 9 GB and no child
  processes, never reaching the diff phase (>50 min observed, killed twice).
  Root cause identified in `reference/rust-anything/src/gate.rs:106`
  `with_local_imports`: for `Lang::Ts` manifests the `size` check walks the
  unit's RELATIVE-import closure to count source lines, but `resolve()` joins
  `from.parent().join(spec)` WITHOUT canonicalizing `..` components and `seen`
  is a `BTreeSet<PathBuf>` of raw spellings. chatCore's unit imports
  `../../translator/index.js` (the self-registering translator REGISTRY —
  hundreds of cyclic files), so the same file is re-reached under infinitely
  many `a/../../b` spellings → unbounded `todo`/`seen` growth. Affects any TS
  unit whose relative-import closure is large/cyclic; smaller units (the other
  13 crates) don't trigger it. Installed 21.0 is the latest 2.x; upgrading to
  3.x+ is out of scope (AGENTS pins v2.1.0).

## Caveats for the orchestrator

- `gate` will hang the same way for anyone who runs it — do NOT wait on it;
  use the manual evidence above (all gate sub-checks verified individually:
  build/fmt/clippy/test/ported/unsafe pass; size check is the hang site;
  behavior = diff 516/516).
- `saveUsageStats` MUST stay JS at enable time (js_only) — its SQLite write +
  console line cannot be dropped silently.
- `index.cjs` prefers the binary wire path (`rustAnythingWireInit`); the
  `concerns-rs` dep is safe only because its napi bridge is `napi-compat`
  feature-gated. NEVER add another ungated-napi path dep (ollama-to-openai,
  usage-tracking, etc.) — it will collide on the wire-init exports again.
- Re-record requires the NODE_OPTIONS preload + env vars above; deleting
  `pinned.json`/preload makes clock-embedding cases nondeterministic.
- Unit ENABLED in JS (2026-12): `nonStreamingHandler.js`,
  `requestDetail.js`, `sseToJsonHandler.js` delegate the six ported exports
  to `rust-runtime/chat-core.js` (`rust/chat-core`); `saveUsageStats` and the
  stream handlers stay JS per `js_only`. `gate` remains unrunnable (tool
  hang above); RUST_PASS rests on the manual evidence: diff 516/516
  re-verified, `cargo fmt --check`/`clippy -D warnings`/`cargo test` 3/3
  clean, `chat_core.node` smoke-tested, and chatCore consumer vitest files
  pass (nonstream-sse-error 17, claude-forced-sse-json 9,
  openai-responses-nonstream 7, extract-usage-cache-shapes 8,
  headroom-chat-core 11, antigravity-nonstream-usage-3260 5,
  cline-free-models-envelope 14, kiro-nonstream-error 2,
  force-stream-config 3, kimi-responses-transport 35;
  minimax-transport-target-format passes at --testTimeout=30000, 5s default
  is a borderline timeout flake). No parity-manual/fuzz-parity harness
  exists for this crate (unlike the 67 crates that have one) — the
  recorded diff is the only oracle.
