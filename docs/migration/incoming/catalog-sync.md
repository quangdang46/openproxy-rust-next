# catalog-sync — src/app/api/models/catalog-sync/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/models/catalog-sync/` (`GET`,`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: GET reads `CATALOG_FILE` via fs + `getSyncState()`; POST awaits `syncModelCatalog()` — all fs/service IO + `NextResponse.json`. Zero portable surface — stays-JS. Crate is a documented js_only stub; builds clean. `enable` must NOT be run — nothing to switch on. `enable` must NOT be run — nothing to switch on.
