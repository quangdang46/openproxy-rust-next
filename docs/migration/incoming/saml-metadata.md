# saml-metadata — src/app/api/auth/saml/metadata/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/saml/metadata/` (`GET` js_only) | behavioral-spec — auth area | local | no (pending enable) | n/a | PARTIAL |

Notes: Single GET: `getSettings` (SQLite) + `generateSamlMetadata` + `new URL(request.url)` — IO-bound, correctly js_only. Crate `rust/metadata`, `.node` built.
