# saml-start — src/app/api/auth/saml/start/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/saml/start/` (`GET` js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases; gate 16 pass / FAIL recording+behavior (empty cases) | BLOCKED |

Notes: GET does getSettings (SQLite), buildSamlAuthorizeUrl (SAML crypto), cookies().set, NextResponse.redirect — all IO/request-scoped, stays JS. `next/server`+`next/headers` imports are unresolvable under plain-node record (same as devin-settings; loader stubs exist in rust/devin-settings if needed). Gate fails only on empty recording — inherent. `enable` no-op — safe.
