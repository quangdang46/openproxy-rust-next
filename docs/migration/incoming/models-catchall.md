# models-catchall — src/app/api/v1/models/[...model]/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/models/[...model]/` (`GET`,`OPTIONS` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: GET joins catch-all param, maps kind slugs via KIND_SLUG_MAP, awaits `getKeyAccessContext` + `buildModelsList`/`filterModelsListForKey` (service+DB IO) → js_only; OPTIONS is a CORS `Response`. Only pure logic is the inline slug map — stays with handler. stays-JS. Crate is a documented js_only stub; builds clean. `enable` must NOT be run — nothing to switch on.
