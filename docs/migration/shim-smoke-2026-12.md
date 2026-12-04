# Rust shim smoke test — 2026-12

End-to-end smoke test of every enabled Rust shim on Windows
(`win32 x64`, Node v24.14.1), run from `js/9router`.

## Method

1. For each `js/9router/rust-runtime/*.js` (generated one-liner shims that
   call `require("./load").loadRust("<crate>")`):
   `node -e "const m=require('./rust-runtime/<f>.js'); console.log(Object.keys(m).length)"`
   — executed in-process with try/catch per file (one require per shim,
   errors captured individually; equivalent to the per-file `node -e` check).
2. CLI `loadRust` targets exercised via `cli/src/rust.js`
   (packaged path `cli/vendor/rust/<crate>/index.cjs` hit first).
3. Pure-function exports called with trivial args on a sample of crates.
4. Grepped `js/9router` (excluding `node_modules`, `rust-runtime/`, `.next`)
   for direct `require(`/`import` paths into `../rust/` and verified each
   resolved target exists on disk.

## Results

- **rust-runtime shims: 146/146 loaded OK, 0 failures.** No missing `.node`,
  no bad paths, no syntax errors. Per-shim export counts below.
- **CLI loadRust: 4/4 OK** — `cli-cmd-connectTools` (4 exports),
  `cli-cmd-xaiVideo` (4), `cli-utils` (40), `cli-hooks` (4). All resolved via
  `cli/vendor/rust/<crate>/index.cjs`.
- **Direct requires outside `rust-runtime/`: 20 paths verified, all resolve:**
  - `gitbook/constants/docsConfig.js` and `gitbook/constants/languages.js` →
    `../../../../rust/gitbook-constants/index.cjs` →
    `<repo>/rust/gitbook-constants/index.cjs` (exists).
  - 18 ESM `import { revive } from "../../../../../rust/<crate>/revive.mjs"`
    under `open-sse/translator/{request,response}/` →
    `<repo>/rust/<crate>/revive.mjs` — all 18 files exist:
    antigravity-to-openai-request, claude-to-kiro-request, claude-to-openai,
    gemini-to-openai-request, openai-responses-request,
    openai-to-claude-request, openai-to-commandcode, openai-to-cursor-request,
    openai-to-gemini-request, openai-to-kiro-request, openai-to-ollama,
    openai-to-vertex, claude-to-openai-response, commandcode-to-openai,
    kiro-to-claude-response, kiro-to-openai, openai-responses-response,
    openai-to-claude-response.
- **Export-call spot checks (no throws):**
  - `combo-utils`: `isZeroContentResponse({})` → `false`;
    `getComboModelsFromData('gpt-5')` → `null`;
    `detectRequiredCapabilities({})` → `''`.
  - `thinking-levels`: `getThinkingLevels('gpt-5')` → `null` (no throw).
  - `cursor-checksum`: `generateHashed64Hex('abc')` → `ba7816bf8f01cfea…`.
  - `model-markers`: `stripModelContextMarker('claude[1m] x')` → object, no throw.
  - `error-utils`: `buildErrorBody({status:500,message:'x'})` → JSON error body.
  - `upstream-headers`: `upstreamResponseHeaders({status:200,headers:{a:'b'}})` → `{}`.
  - `translator-formats`: `detectFormatByEndpoint('/v1/chat/completions')` → `null` (no throw).

## Failures / fixes

None. No shim failed to load; no path bugs found; nothing required fixing.
No port-level issues observed at load or trivial-call level (deeper
behavioral parity is covered by rust-anything record/diff, not this smoke
test).

Note: `rust-runtime/load.js` is the shared loader (not a shim) and is
excluded from the table; it loads successfully as a dependency of every
shim. `rust-runtime/` contains 147 `.js` files = 146 shims + `load.js`.

Raw per-shim data: `docs/migration/shim-smoke-2026-12-results.tsv`.

## Per-shim results

| Shim | Status | Exports |
|---|---|---|
| `rust-runtime/account-fallback.js` | OK | 14 |
| `rust-runtime/antigravity-to-openai-request.js` | OK | 1 |
| `rust-runtime/aws-credentials.js` | OK | 6 |
| `rust-runtime/aws-event-stream.js` | OK | 6 |
| `rust-runtime/aws-sigv4.js` | OK | 6 |
| `rust-runtime/capacity-adapter.js` | OK | 6 |
| `rust-runtime/chatgpt-web-adapter.js` | OK | 12 |
| `rust-runtime/chatgpt-web-attachments.js` | OK | 6 |
| `rust-runtime/chatgpt-web-browser-session.js` | OK | 8 |
| `rust-runtime/chatgpt-web-delta.js` | OK | 4 |
| `rust-runtime/chatgpt-web-first-party.js` | OK | 12 |
| `rust-runtime/chatgpt-web-imagegen-http.js` | OK | 4 |
| `rust-runtime/chatgpt-web-sentinel.js` | OK | 4 |
| `rust-runtime/claude-cloaking.js` | OK | 5 |
| `rust-runtime/claude-format.js` | OK | 22 |
| `rust-runtime/claude-signature.js` | OK | 6 |
| `rust-runtime/claude-to-kiro-request.js` | OK | 4 |
| `rust-runtime/claude-to-openai-response.js` | OK | 4 |
| `rust-runtime/claude-to-openai.js` | OK | 4 |
| `rust-runtime/client-detector.js` | OK | 6 |
| `rust-runtime/cline-auth.js` | OK | 6 |
| `rust-runtime/cline-envelope.js` | OK | 4 |
| `rust-runtime/codex-tool-schema.js` | OK | 7 |
| `rust-runtime/combo-utils.js` | OK | 3 |
| `rust-runtime/commandcode-headers.js` | OK | 4 |
| `rust-runtime/commandcode-models.js` | OK | 1 |
| `rust-runtime/commandcode-to-openai.js` | OK | 4 |
| `rust-runtime/copilot-models.js` | OK | 1 |
| `rust-runtime/count-tokens.js` | OK | 4 |
| `rust-runtime/cursor-checksum.js` | OK | 3 |
| `rust-runtime/cursor-models.js` | OK | 4 |
| `rust-runtime/cursor-protobuf.js` | OK | 22 |
| `rust-runtime/cursor-resp.js` | OK | 4 |
| `rust-runtime/db-helpers.js` | OK | 8 |
| `rust-runtime/db-migrations.js` | OK | 4 |
| `rust-runtime/deepseek-pow.js` | OK | 6 |
| `rust-runtime/deepseek-stream-format.js` | OK | 5 |
| `rust-runtime/deepseek-web-tool-binding.js` | OK | 8 |
| `rust-runtime/deepseekwebtools-rs.js` | OK | 8 |
| `rust-runtime/embedding-providers.js` | OK | 6 |
| `rust-runtime/empty-failover.js` | OK | 5 |
| `rust-runtime/error-utils.js` | OK | 4 |
| `rust-runtime/executors-browser-check.js` | OK | 6 |
| `rust-runtime/executors-cursor.js` | OK | 9 |
| `rust-runtime/executors-deepseek_web.js` | OK | 7 |
| `rust-runtime/executors-gemini_web.js` | OK | 7 |
| `rust-runtime/executors-grok_cli.js` | OK | 10 |
| `rust-runtime/executors-index.js` | OK | 5 |
| `rust-runtime/executors-opencode_zen.js` | OK | 6 |
| `rust-runtime/executors-perplexity_web.js` | OK | 11 |
| `rust-runtime/executors-uc-web.js` | OK | 6 |
| `rust-runtime/executors-windsurf.js` | OK | 9 |
| `rust-runtime/gemini-cookies.js` | OK | 6 |
| `rust-runtime/gemini-to-openai-request.js` | OK | 4 |
| `rust-runtime/gemini-to-openai.js` | OK | 4 |
| `rust-runtime/gemini-web-capabilities.js` | OK | 3 |
| `rust-runtime/gemini-web-mode-selection.js` | OK | 2 |
| `rust-runtime/gemini-web.js` | OK | 4 |
| `rust-runtime/grok-cli-models.js` | OK | 1 |
| `rust-runtime/grok-web-tools.js` | OK | 7 |
| `rust-runtime/headroom.js` | OK | 4 |
| `rust-runtime/hermes-settings.js` | OK | 60 |
| `rust-runtime/i18n.js` | OK | 6 |
| `rust-runtime/image-providers.js` | OK | 6 |
| `rust-runtime/image-sniff.js` | OK | 2 |
| `rust-runtime/kimchi-models.js` | OK | 2 |
| `rust-runtime/kiro-external-idp.js` | OK | 10 |
| `rust-runtime/kiro-session-replay.js` | OK | 6 |
| `rust-runtime/kiro-to-claude-response.js` | OK | 2 |
| `rust-runtime/kiro-to-openai.js` | OK | 4 |
| `rust-runtime/lib-auth.js` | OK | 33 |
| `rust-runtime/lib-db.js` | OK | 4 |
| `rust-runtime/max-tokens.js` | OK | 4 |
| `rust-runtime/mimo-account.js` | OK | 4 |
| `rust-runtime/minimax-code-usage.js` | OK | 2 |
| `rust-runtime/mitm.js` | OK | 14 |
| `rust-runtime/model-catalog.js` | OK | 4 |
| `rust-runtime/model-markers.js` | OK | 4 |
| `rust-runtime/model-utils.js` | OK | 4 |
| `rust-runtime/muse-web-prompt.js` | OK | 2 |
| `rust-runtime/muse-web.js` | OK | 16 |
| `rust-runtime/network-lib.js` | OK | 16 |
| `rust-runtime/nous.js` | OK | 12 |
| `rust-runtime/oauth-constants.js` | OK | 6 |
| `rust-runtime/oauth-provider-helpers.js` | OK | 12 |
| `rust-runtime/oauth-providers.js` | OK | 22 |
| `rust-runtime/oauth-services.js` | OK | 11 |
| `rust-runtime/oauth-utils.js` | OK | 42 |
| `rust-runtime/ollama-to-openai.js` | OK | 6 |
| `rust-runtime/open-sse-config.js` | OK | 58 |
| `rust-runtime/openai-format.js` | OK | 4 |
| `rust-runtime/openai-responses-request.js` | OK | 14 |
| `rust-runtime/openai-responses-response.js` | OK | 5 |
| `rust-runtime/openai-to-antigravity.js` | OK | 4 |
| `rust-runtime/openai-to-claude-request.js` | OK | 6 |
| `rust-runtime/openai-to-claude-response.js` | OK | 4 |
| `rust-runtime/openai-to-commandcode.js` | OK | 4 |
| `rust-runtime/openai-to-cursor-request.js` | OK | 4 |
| `rust-runtime/openai-to-gemini-request.js` | OK | 21 |
| `rust-runtime/openai-to-kiro-request.js` | OK | 4 |
| `rust-runtime/openai-to-ollama.js` | OK | 4 |
| `rust-runtime/openai-to-vertex.js` | OK | 23 |
| `rust-runtime/opencode-fingerprint.js` | OK | 10 |
| `rust-runtime/provider-capabilities.js` | OK | 10 |
| `rust-runtime/provider-models.js` | OK | 28 |
| `rust-runtime/provider-pricing.js` | OK | 11 |
| `rust-runtime/provider-registry.js` | OK | 8 |
| `rust-runtime/provider-utils.js` | OK | 8 |
| `rust-runtime/proxy-fetch.js` | OK | 4 |
| `rust-runtime/qoder-constants.js` | OK | 28 |
| `rust-runtime/qoder-context-tier.js` | OK | 10 |
| `rust-runtime/qoder-cosy.js` | OK | 3 |
| `rust-runtime/qoder-encoding.js` | OK | 4 |
| `rust-runtime/qoder-models.js` | OK | 2 |
| `rust-runtime/qoder-queue.js` | OK | 10 |
| `rust-runtime/qoder-sse.js` | OK | 4 |
| `rust-runtime/reasoning-content-injector.js` | OK | 4 |
| `rust-runtime/responses-stream-helpers.js` | OK | 6 |
| `rust-runtime/responsesapi-rs.js` | OK | 12 |
| `rust-runtime/rtk-autodetect.js` | OK | 2 |
| `rust-runtime/rtk-filters.js` | OK | 26 |
| `rust-runtime/rtk-system-inject.js` | OK | 2 |
| `rust-runtime/search-handlers.js` | OK | 10 |
| `rust-runtime/session-manager.js` | OK | 18 |
| `rust-runtime/shared-constants.js` | OK | 22 |
| `rust-runtime/shared-utils.js` | OK | 37 |
| `rust-runtime/src-lib.js` | OK | 40 |
| `rust-runtime/sse-utils.js` | OK | 6 |
| `rust-runtime/sse.js` | OK | 6 |
| `rust-runtime/stream-helpers.js` | OK | 16 |
| `rust-runtime/systemone-router.js` | OK | 4 |
| `rust-runtime/tag-blocks.js` | OK | 4 |
| `rust-runtime/thinking-levels.js` | OK | 2 |
| `rust-runtime/token-refresh-providers.js` | OK | 23 |
| `rust-runtime/token-refresh.js` | OK | 5 |
| `rust-runtime/tool-deduper.js` | OK | 5 |
| `rust-runtime/translator-concerns.js` | OK | 70 |
| `rust-runtime/translator-formats.js` | OK | 4 |
| `rust-runtime/tts-providers.js` | OK | 7 |
| `rust-runtime/upstream-headers.js` | OK | 5 |
| `rust-runtime/usage-services.js` | OK | 30 |
| `rust-runtime/usage-tracking.js` | OK | 24 |
| `rust-runtime/video-providers.js` | OK | 4 |
| `rust-runtime/web-cookie-auth.js` | OK | 18 |
| `rust-runtime/web-tools.js` | OK | 16 |
| `rust-runtime/zed-auth.js` | OK | 14 |
