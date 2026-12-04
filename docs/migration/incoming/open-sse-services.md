# open-sse-services — open-sse/services/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/` (33 files, 0 dir-level exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs | PARTIAL |

Notes: Coverage-map fragment. 15 of 33 files have crates; the rest are
mostly IO/state-bound. The `usage/` and `tokenRefresh/` SUBDIRS are
separate plan units with their own crates (`usage-services`,
`token-refresh-providers`).

Covered files → crates:

| File | Crate |
|---|---|
| `accountFallback.js` | `rust/account-fallback` |
| `capacityAdapter.js` | `rust/capacity-adapter` |
| `combo.js` | `rust/combo-utils` |
| `commandcodeModels.js` | `rust/commandcode-models` |
| `copilotModels.js` | `rust/copilot-models` |
| `cursorModels.js` | `rust/cursor-models` |
| `emptyFailover.js` | `rust/empty-failover` |
| `grokCliModels.js` | `rust/grok-cli-models` |
| `kimchiModels.js` | `rust/kimchi-models` |
| `minimaxCodeUsage.js` | `rust/minimax-code-usage` |
| `model.js` | `rust/model-utils` |
| `nous.js` | `rust/nous` |
| `provider.js` | `rust/provider-utils` |
| `qoderModels.js` | `rust/qoder-models` |
| `systemoneRouter.js` | `rust/systemone-router` |
| `tokenRefresh.js` | `rust/token-refresh` |

Uncovered files — triage:

| File | Verdict |
|---|---|
| `browserPool.js` | js_only (browser launch/pool, env+process) |
| `browserProfileCache.js` | mixed — `formatBytes` pure; `pruneProfileCaches` fs |
| `clinepassModels.js` | js_only (credential fetch) |
| `compact.js` | mixed — `getComboModelsFromData` pure string parse (line 11); `handleComboChat` orchestration |
| `grokTlsClient.js` | js_only (`grokTlsFetch` TLS client; `isCloudflareChallenge` pure-ish) |
| `kiroModels.js` | js_only (model resolve + cache state + fetch) |
| `lazyRuntime.js` | js_only (`loadRuntimeDep` dynamic require, env) |
| `minimaxCodeLease.js` | js_only (auth-lease protocol over sockets/fs; consts only are portable) |
| `oauthCredentialManager.js` | portable candidate — `getCredentialExpiryMs`, `getCredentialLastRefreshMs`, `isCodexRefreshStale`, `shouldRefreshCredentials` are pure time checks (lines 28-45+) |
| `obscura.js` | js_only (server process/browser) |
| `opencodeTlsClient.js` | js_only (TLS fetch + session map; `normalizeProxyKey` pure-ish in `__test__`) |
| `projectId.js` | js_only (cache timers + token fetch) |
| `thoughtSignatureStore.js` | js_only-ish — module-level `Map` state (`storeGeminiThoughtSignature` etc.); `signatureFamily` pure |
| `usage.js` | js_only (re-exports + `getUsageForProvider` network) |
| `virtualDisplay.js` | js_only (env/process/Xvfb) |
| `webIdentity.js` | js_only (`fetchWebIdentity` network; `cookieJar` pure-ish) |
| `webLogin.js` | js_only (browser login flows) |
| `webLoginConfig.js` | portable candidate — `WEB_LOGIN_CONFIGS` data + `getWebLoginConfig`/`listWebLoginProviders` pure lookups (lines 10-86) |

Follow-up: `oauthCredentialManager.js` and `webLoginConfig.js` are the
only clearly portable uncovered files — small per-file bridges if wanted.
