# shared-constants — src/shared/constants/ (agent-16 assignment)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/shared/constants/` (`getProviderModelsForMapping`, `buildManagedMcpServers`, `keyAccessDeniedMessage`, `getModelKind`, `isSttTransport`, `isOpenAICompatibleProvider`, `isAnthropicCompatibleProvider`, `isCustomEmbeddingProvider`, `getSkillRawUrl`, `getSkillBlobUrl`) | behavioral-spec/04-core-engine/provider-utils.md | local | no (pending enable) | diff 212/212, gate pass | PARTIAL |

Notes: 212 recorded cases, 93% line coverage of the unit's function bodies.
Ported the 10 pure helpers. `js_only` (5): `isValidModel`,
`getProviderByAlias`, `resolveProviderId`, `getProviderAlias`,
`getProvidersByKind` — all close over `AI_PROVIDERS`/`PROVIDER_MODELS`,
assembled from `open-sse/providers/registry` + `open-sse/config/providerModels.js`
at module load; not portable without that data (owned by other units).
All exported *data* (COLORS, CLI_TOOLS, MITM_TOOLS, SKILLS, THINKING_CONFIG,
APP_CONFIG, …) is import-time constants, not function exports — stays JS-side
per convention. `buildManagedMcpServers` port replicates the
`/\/sse(\b|\/)/i` regex and JS object key ordering (array-index keys first)
for `toolPolicy`. Edge noted: `to_js_string` does not reproduce
`Date.prototype.toString` for `$date` markers (not reachable from plain JSON).
