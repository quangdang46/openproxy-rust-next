# shared-constants — src/shared/constants/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/shared/constants/` (`getProviderModelsForMapping`, `buildManagedMcpServers`, `keyAccessDeniedMessage`, `getModelKind`, `isSttTransport`, `isOpenAICompatibleProvider`, `isAnthropicCompatibleProvider`, `isCustomEmbeddingProvider`, `getSkillRawUrl`, `getSkillBlobUrl`) | behavioral-spec | local | no (pending enable) | diff 212/212, gate pass | RUST_PASS |

Notes: re-recorded (stale hash); 212 cases. 5 extra stubs
(`isValidModel`, `getProviderByAlias`, `resolveProviderId`,
`getProviderAlias`, `getProvidersByKind`) return `js_only` errors — they
need the AI_PROVIDERS/model data tables and are not in the recorded
contract.
