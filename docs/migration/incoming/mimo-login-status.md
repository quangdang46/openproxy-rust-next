# mimo-login-status — src/app/api/oauth/xiaomi-mimo/login/status/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/xiaomi-mimo/login/status/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: GET resolves the login session from the httpOnly cookie (`sessionFromRequest`/`readSessionIdentity`/`attachSessionCookie` — session+cookie IO) and mutates `res.cookies`. Zero portable surface — stays-JS. Crate is a documented js_only stub; builds clean. `enable` must NOT be run — nothing to switch on. `enable` must NOT be run — nothing to switch on.
