# Test Baseline — 2026-12 (pre-enable-phase)

Captured **before** the Rust enable-phase lands, so enable-phase agents can
distinguish pre-existing failures from regressions they introduce.

## How this was produced

- Repo: `js/9router` (Windows, `C:\Users\dang.tran\Documents\Projects\openproxy-rust-next\js\9router`)
- Command: `cd tests && npx vitest run` (vitest v4.1.12)
- Duration: ~276 s. Root `npm install` and `tests/` deps were already installed.
- Reference: `tests/__baseline__/known-fails.txt`, `tests/__baseline__/verify-*.mjs`

## Totals (vitest summary)

| Metric | Count |
|---|---|
| Test Files | **32 failed** / 407 passed / 17 skipped (456 total) |
| Tests | **57 failed** / 4554 passed / 14 expected-fail / 101 skipped / 1 todo (4727 total) |
| Snapshots | **14 written**, **7 failed** |
| Failed Suites (file-level) | 9 |

> ⚠️ **Caveat:** the working tree already contained ~180 modified/untracked
> files before this run (in-flight migration work). This baseline reflects the
> **current working tree**, not a clean HEAD. Failures below may already be
> caused by that in-flight work.

> ⚠️ **Side effect:** vitest wrote 14 new snapshots into 4 files under
> `tests/translator/__snapshots__/` (`golden-request`, `golden-response-stream`,
> `golden-translator-concerns`, `golden-url-header` `.snap`) — new entries for
> providers such as `chatgpt-web`, `deepseek-web`, etc. that previously had no
> snapshot. These files now show as modified in `git status`.

## Baseline-verify scripts

| Script | Result |
|---|---|
| `verify-alias.mjs` | ✅ PASS — alias resolution byte-for-byte equal (132 tokens) |
| `verify-oauth-urls.mjs` | ✅ PASS — OAuth URLs byte-for-byte equal |
| `verify-providers.mjs` | ❌ **FAIL** — 3 field diffs vs `providers-baseline.json`: `nvidia.timeoutMs: undefined → 90000`; providers added: `sensenova`, `runcrate` |
| `verify-no-regression.mjs` | not run — requires a jest-style `results.json` (`testResults`/`assertionResults`); vitest does not emit that format. Needs the `current.json` regeneration pipeline. |

## Failing test files

### A. Expected — listed in `tests/__baseline__/known-fails.txt`

| File | Failing tests | known-fails coverage |
|---|---|---|
| `unit/oauth-cursor-auto-import.test.js` | 8 | all 8 entries match known-fails.txt |
| `unit/claude-header-forwarding.test.js` | 2 | both match (gotScraping routing + got-scraping fallback) |
| `unit/combo-autoswitch.test.js` | 2 | both match |
| `unit/security-audit.test.js` | 1 | AUDIT-002 byApiKey masking — match |
| `unit/openai-to-claude.test.js` | 1 | match |
| `unit/translator-request-normalization.test.js` | 4 | all 4 match |
| `unit/db-benchmark.test.js` | suite fail ×2 | `lowdb` package missing (known-fails: "<suite failed to load>") + EPERM temp cleanup |
| `unit/embeddings.cloud.test.js` | suite fail | imports missing `cloud/` worker dir (known-fails) |
| `unit/kiro-external-idp.test.js` | 2 | 1 of 2 matches known-fails; **1 NEW** (see §C) |
| `unit/mimo-free.live.test.js` | 2 | 1 of 2 matches known-fails; **1 NEW** (see §C) |

### B. Expected per `js/9router/CLAUDE.md` (NOT in known-fails.txt)

| File | Failing tests | Reason |
|---|---|---|
| `unit/xai-oauth-service.test.js` | 3 (all 5s timeouts) | CLAUDE.md documents this file times out when the xAI endpoint-discovery fetch isn't reachable/mocked. Network/environment-dependent. |

### C. NEW failures — NOT in known-fails.txt (treat as baseline regressions/environmental until triaged)

**Suite-level (file fails to complete):**

| File | Error |
|---|---|
| `unit/cached-token-e2e.test.js` | `EPERM, Permission denied` on `fs.rmSync` of temp dir in `afterAll` (Windows file-lock; tests themselves appear to run) |
| `unit/db-concurrent.test.js` | same EPERM temp-dir cleanup |
| `unit/db-sqlite-vs-lowdb.test.js` | same EPERM temp-dir cleanup |
| `unit/request-details-tab.test.js` | same EPERM temp-dir cleanup |
| `unit/zed-live-models.test.js` | same EPERM temp-dir cleanup |
| `unit/zed-native-auth.test.js` | same EPERM temp-dir cleanup |
| `unit/nvidia-params.test.js` | "No test suite found in file" — file uses `node:test`/`node:assert` imports instead of vitest APIs, so vitest collects 0 tests |

**Test-level:**

| File | Failing tests | Notes |
|---|---|---|
| `translator/golden-url-header.test.js` | 7 snapshot mismatches | `cline`, `clinepass`, `codebuddy-cn`, `codebuddy-intl`, `kimi`, `minimax-code`, `minimax-code-global` → headers (apiKey/oauth). Consistent with `verify-providers.mjs` drift (provider config changed vs baseline). |
| `unit/qoder-proxy-replay.test.js` | 6 | all "Qoder signed inference transport" cases (proxy replay / COSY identity / cancellation) |
| `unit/codex-refresh-token.test.js` | 4 | refreshCodexToken rotation + CodexExecutor credential lifecycle |
| `unit/antigravity-ide-version.test.js` | 3 | IDE version override byte-preservation cases |
| `unit/codex-stt-transport.test.js` | 3 | WAV→PCM16 conversion / malformed audio / relay metadata |
| `unit/codex-stt-persisted-refresh.test.js` | 1 | persisted refresh service before expired-account OAuth audio |
| `unit/codex-tool-normalization.test.js` | 1 | escaped literal property text / schema identity |
| `unit/combo-credit-fallback.test.js` | 1 | "routes a 400 response correctly: Bad request" |
| `unit/compatible-provider-connections.test.js` | 1 | creates API-key connection for OpenAI-compatible node |
| `unit/db-null-byte-params.test.js` | 1 | `stripNullBytes` passes non-string values through |
| `unit/headroom-detect.test.js` | 1 | prefers interpreter with headroom-ai installed |
| `unit/headroom-responses-format.test.js` | 1 | openai-responses history skip (#2132) |
| `unit/model-routing.test.js` | 1 | built-in provider aliases ahead of compatible node prefixes |
| `unit/runtime-install-scope.test.js` | 2 fail entries | same test name "installs locally with inherited npm global=undefined" reported twice |
| `unit/kiro-external-idp.test.js` | +1 NEW | "rejects external_idp refresh endpoints outside Microsoft login" (the other failure is known) |
| `unit/mimo-free.live.test.js` | +1 NEW | "bootstrap returns 200 with JWT" — live network test; likely upstream/network, not code |

## Guidance for enable-phase agents

- **Safe to ignore (pre-existing):** everything in §A and §B.
- **§C EPERM temp-cleanup failures** are Windows-environment flakes in
  `afterAll`/`afterEach` `rmSync` — likely not real regressions, but they do
  mark the file failed; re-run the single file to confirm.
- **§C snapshot mismatches + `verify-providers.mjs` drift** indicate the
  provider registry in the working tree already diverges from
  `providers-baseline.json` / committed snapshots (`sensenova`, `runcrate`
  added; `nvidia.timeoutMs` added; header changes for cline/clinepass/
  codebuddy/kimi/minimax). If your module touches provider config or
  `buildHeaders`, these are pre-existing — do not "fix" them as part of an
  unrelated module PR.
- Any failure **not listed here** is a NEW regression — investigate before
  proceeding.
