# src-lib — src/lib/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/` (19 exports: isValidComboPresetName, isXaiModel, normalizeProviderSpecificData, parseGrokBuildConfig, applyGrokBuildConfig, resetGrokBuildConfig, getGrokSubagentSlot, resolveMimoRegionBase, originOf, clearedSessionCookie, encodeSessionCookie, decodeSessionCookie, sessionFromRequest, readSessionIdentity, rewriteMimoBases, deRewriteUrl, isAccountProxyPath, isMimoTakeoverPath, takeoverUpstreamPath) | behavioral-spec — src/lib area | local | no (pending enable) | record 1304 cases, diff 1304/1304, gate pass | RUST_PASS |

Notes: port.rs was a 272-line all-stub scaffold; rewritten to ~1870 lines
covering the pure exports (combo-name validation, xAI model check, provider
specific-data normalization, grok build-config TOML get/set/reset, mimo
region/origin/rewrite/deRewrite, session-cookie codec + sessionFromRequest/
readSessionIdentity, account-proxy/takeover path predicates). 16 further
exports moved to `js_only` (network/session IO: beginSession,
attachSessionCookie, ensureServiceSession, loginUpstreamFetch,
proxyAccountRequest, runTakeover, listTtsVoices; module state:
getConsoleLogs/getConsoleEmitter; fs: syncToJson, writeAliasForTool;
registry-dependent: buildCursorPresetItems, buildClaudePresetItems,
usesAwsCredentialForm, toProviderConnectionResponse, normalizeProviderId).
Re-recorded on Windows (original recording stale — CRLF checkout). Notable
JS semantics preserved: UTF-16 indexing, `$`-markers, V8 TypeError shapes
(`pathname.startsWith is not a function`), Array.prototype.slice fallthrough
in takeoverUpstreamPath, TOML section/field regexes for grok build config.
