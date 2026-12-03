# social-authorize — src/app/api/oauth/kiro/social-authorize/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/kiro/social-authorize/` (`GET` js_only) | behavioral-spec — oauth area | local | no (pending enable) | n/a | PARTIAL |

Notes: Single GET handler: `generatePKCE` (crypto randomness) + `KiroService.buildSocialLoginUrl` + URL/searchParams — IO/env-bound, correctly js_only. Crate `rust/social-authorize`, `.node` built.
