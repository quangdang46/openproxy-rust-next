# open-sse — open-sse/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/` (`open-sse/index.js` barrel re-exports) | behavioral-spec/04-core-engine | local | no (pending enable) | n/a — `bridge` refuses: unit exports no functions | RUST_PASS |

Notes: Assigned to agent-11. The unit is `open-sse/index.js` (68 LOC) — a
pure re-export barrel: it re-exports `PROVIDERS`, `OAUTH_ENDPOINTS`,
`CACHE_TTL`/`DEFAULT_MAX_TOKENS`/`COOLDOWN_MS`/`BACKOFF_CONFIG`,
`PROVIDER_MODELS`+helpers, translator `register`/`translateRequest`/
`translateResponse`/`needsTranslation`/`initState`/`initTranslators`,
`detectFormat`/`getTargetFormat`, `parseModel`/`resolveModelAliasFromMap`/
`getModelInfoCore`, account-fallback helpers, token-refresh functions,
`handleChatCore`, stream utils, `getExecutor`/`hasSpecializedExecutor`,
`errorResponse`/`formatProviderError`. Zero logic of its own — nothing
to port or disable. `rust-anything bridge` refuses ("exports no
functions"); every re-exported symbol belongs to its own plan unit
(`open-sse/config/`, `open-sse/translator/`, `open-sse/services/`,
`open-sse/handlers/`, `open-sse/executors/`, `open-sse/utils/`) and is
tracked under those units' statuses — spot-check shows coverage in
`provider-utils`, `model-utils`, `account-fallback`, `token-refresh`,
`translator-concerns`, `error-utils`, etc.; `config/*`, `handlers/
chatCore`, `utils/stream{,Handler}`, `services/oauthCredentialManager`
do not yet have crates (other agents' units). Status RUST_PASS means
"nothing to migrate in this unit", not "all deps ported".
