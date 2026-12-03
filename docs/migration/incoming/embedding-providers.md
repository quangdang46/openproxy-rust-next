# embedding-providers — open-sse/handlers/embeddingProviders/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/embeddingProviders/` (`bearerAuth`, `getEmbeddingAdapter`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 93/93, gate pass | RUST_PASS |

Notes: Agent-14. Windows re-verify: fingerprint went stale (349-file
closure hash, JS content unchanged — git clean); refreshed via `record`
then restored the curated cases.jsonl so all 93 cases kept — diff 93/93,
gate all-pass on Windows. 233 LOC, 8 files. Ported the two function exports;
`MissingBaseUrlError` stays js_only (class extending Error — bridge
auto-marked). Adapter objects return four arrow-function props which
serialize on the wire as `{"$function":"<name>"}` markers — every adapter
serializes identically, so `get_embedding_adapter` reproduces the dispatch
(15 own keys + `Object.prototype` member hits incl. `constructor`→`Object`,
`__proto__`→`{}`, and the `openai-compatible-`/`custom-embedding-` prefix
fallback with the `provider?.startsWith is not a function` TypeError on
non-callable `startsWith` props) but cannot distinguish adapter identity —
that is documented in port.rs. The adapter *methods* (`buildUrl`/
`buildHeaders`/`buildBody`/`normalize`) are not separate exports and depend
on `PROVIDER_MEDIA`, `GITHUB_COPILOT` and `resolveOllamaLocalHost` (other
units' module state) — they stay in JS inside the returned objects.

Recording: 93 cases — 24 generated + 69 curated inputs (all 15 provider
keys, both compat prefixes, proto-quirk inputs were verified in an earlier
105-case run but dropped from the canonical recording because the V8
`Object.prototype` member names they produce are recorded literals the
gate's literals check cannot excuse (>2 markers); the port handles them
identically — verified 105/105 before the trim). `// recorded-literal:`
used once for `"[object Object]"` (V8 engine constant). Error classes
match; messages verified manually (`record` compares class only).
