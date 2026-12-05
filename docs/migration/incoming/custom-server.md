# custom-server — custom-server.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `custom-server.js` (132 LOC, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. The Node bootstrap that wraps the Next standalone
server (per js/9router/CLAUDE.md): derives client IP from the TCP socket,
strips attacker-controlled `X-Forwarded-For`, trusts forwarding headers
only from a loopback reverse proxy. Top-level side effects — `http`
server creation, `process.env`, socket inspection. No exported function
API; security-sensitive bootstrap code that must run before Next. Stays
JS permanently (it is the server entrypoint, not portable logic).
