# search-handlers — open-sse/handlers/search/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/search/` (`parseDomainFilter`, `toPageNumber`, `normalizeSearchResponse` + 14 provider normalizers) | behavioral-spec (search) | local | no (pending enable) | diff 630/630, gate pass | RUST_PASS |

Notes: 630 recorded cases (`record --pin-clock`; `new Date().toISOString()` in
every normalizer reads `pinned::now_ms()`), 0 threw, 0 dropped; held-out
108 fresh + 100 perturbed match; fmt/clippy/build/lockfile/advisories green.
`normalizeSearchResponse` ports all 14 normalizers (serper, brave-search,
perplexity, exa, tavily, google-pse, linkup, searchapi, youcom, searxng,
xquik, tinyfish, ollama-search, glm) incl. JS property-access semantics
(`prop`/`prop_opt`/`idx_opt`), `ToString`/`ToNumber`, `encodeURIComponent`,
UTF-16 string handling, and the xquik pagination envelope.

js_only: `handleChatSearch`, `handleSearchCore` (fetch/AbortController/
Response/timers — stay in JS), `getProviderSetting`, `resolveBaseUrl`
(SSRF `assertPublicUrl`), `buildSearchRequest` (typed `SearchRequestParams`
the bridge cannot see). Coverage note: request-builder lines and
`ssrfGuard.js` were never recorded (js_only path).
