# api-keys-id — src/app/api/keys/[id]/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/keys/[id]/` (`GET`,`PUT`,`DELETE` all js_only) | n/a (route handler) | local | no | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: Thin CRUD over localDb (getApiKeyById/updateApiKey/deleteApiKey) + validateKeyAccessInput + NextResponse/console.log. All IO; nothing portable. Fixed generated lib.rs `unused_mut` clippy warnings.
