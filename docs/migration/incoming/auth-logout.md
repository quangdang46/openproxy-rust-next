# auth-logout — src/app/api/auth/logout/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/logout/` (`POST` js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases; gate 16 pass / FAIL recording+behavior (empty cases) | BLOCKED |

Notes: POST mutates the request-scoped cookie store (clearDashboardAuthCookie + oidc_state/oidc_nonce/oidc_code_verifier deletes) — next/headers cookies() cannot cross the bridge, stays JS. `next/headers` also unresolvable under plain-node record. Gate fails only on empty recording — inherent. `enable` no-op — safe.
