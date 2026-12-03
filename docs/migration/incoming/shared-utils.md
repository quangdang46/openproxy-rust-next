# shared-utils — src/shared/utils/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/shared/utils/` (`parseApiKey`, `verifyApiKeyCrc`, `isNewFormatKey`, `planBulkAdd`, `cn`, `getStatusVariant`, `getDeactivatedProviderIds`, `getErrorCode`, `normalizeAllowList`, `keyAccessFromColumns`, `keyAccessToColumns`, `validateKeyAccessInput`, `applyQoderModelNames`, `getProviderCustomModelRows`, `filterProxyPools`, `getVisibleProxyPoolSelection`, `updateProxyPoolSelection`, `collectModelValues`) | behavioral-spec | local | no (pending enable) | diff 2296/2296, gate pass | RUST_PASS |

Notes: re-recorded (stale hash); 2296 cases. Port fixes: `LLM|` prefix on
UTF-16 units (was byte-slice panic); `planBulkAdd` opts `Value` not `Option`
(JS `null` → TypeError); `cn` variadic — index.cjs override encodes full
args array. Clippy autofix ×11.
