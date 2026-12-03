# api-oauth-xiaomi-mimo-login-start — src/app/api/oauth/xiaomi-mimo/login/start/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/xiaomi-mimo/login/start/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: Sole export `POST` is a Next.js route handler — node:http CONNECT
proxy probe, `loginUpstreamFetch` hops, `9r_mimo_login` session cookie,
NextResponse. No portable logic; all js_only. Gate cannot pass with zero
recorded cases by design; crate exists to record the js_only decision. No
`enable` needed — nothing to switch on.
