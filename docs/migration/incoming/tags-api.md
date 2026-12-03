# tags-api — src/app/api/tags/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/tags/` (`OPTIONS`, `GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 2 cases (all `Response` → `{}` on the wire); diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Assigned to agent-11. 14-LOC route
(`src/app/api/tags/route.js`): `OPTIONS` (line 9) returns a CORS
`Response`; `GET` (line 13) returns `Response(JSON.stringify(ollamaModels))`
where `ollamaModels` is a static config constant
(`open-sse/config/ollamaModels.js:1`). Both exports are Response-bound —
Response objects cannot cross the JSON wire — so all exports are `js_only`
per the established route-handler convention (same as `auth-status`,
`claude-settings`). Crate scaffolded, builds clean; every gate check passes
except `recording`/`behavior` (cases.jsonl intentionally empty after
js_only re-record — the 2 recorded cases only observed `{}` and carry no
behavioral information). `port::{options,get}` are `Err` stubs so the
generated bindings compile; `enable` must rewire both to the JS originals.
No portable logic exists in this unit — the only data (`ollamaModels`) is a
static constant owned by the `open-sse/config/` unit.
