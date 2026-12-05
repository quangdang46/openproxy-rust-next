# translator-translate — src/app/api/translator/translate/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/translator/translate/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 90-LOC route (`route.js`). Sole export `POST` (:9) is a
3-step translator-debug pipeline: step 1 detects provider/formats via
`getModelInfo`/`detectFormat`/`getTargetFormat` (:18-25); step 2 runs
`translateRequest(source→OPENAI)` (:28-40); step 3 runs
`translateRequest(OPENAI→target)` then builds url/headers/body via the
provider executor (`getProviderConnections` DB read :60,
`getExecutor().buildUrl/buildHeaders/transformRequest` :75-78). All
imports are `open-sse/*` or `@/sse|@/lib` — unresolvable under plain
Node, and every step is service/DB IO → js_only. The pure pieces
(`detectFormat`, `translateRequest`, `FORMATS`) belong to other plan
units (`open-sse/services`, `open-sse/translator`) already covered.
Scaffold `rust/translator-translate` exists unmodified. Keep JS.
