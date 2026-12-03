# api-models-alias — src/app/api/models/alias/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/models/alias/` (`GET`,`PUT`,`DELETE` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: CRUD over @/models (getModelAliases/setModelAlias/deleteModelAlias) + URL searchParams + NextResponse. All IO; nothing portable. Fixed generated lib.rs `unused_mut` clippy warnings.
