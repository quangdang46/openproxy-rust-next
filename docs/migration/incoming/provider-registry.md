# provider-registry — open-sse/providers/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/providers/` (`resolveProvider`, `wantsThinkingSummaries`, `selectAnthropicBeta`; `mergeAnthropicBeta` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 238/238 + held-out 79, gate pass | RUST_PASS |

Notes: Unit dir partially covered already — capabilities.js/pricing.js/thinkingLevels.js/models/ are RUST_PASS in `provider-capabilities`/`provider-pricing`/`thinking-levels`/`provider-models` crates (marked js_only here with pointers). Ported the uncovered remainder: `schema.js resolveProvider` (PROVIDER_DEFAULTS merge; `timeoutMs` reads `FETCH_CONNECT_TIMEOUT_MS` env with envMs parseInt semantics) and shared.js beta-flag helpers. js_only: `mergeAnthropicBeta` (variadic `...values` cannot cross N-API), `mapStainlessOs`/`mapStainlessArch` (os.platform/arch), catalogOverride fns (fs cache), visionPatterns (already a Rust delegate), index.js/REGISTRY_TEMPLATE.js (module state / template, no exports). Crate dir `rust/provider-registry`.
