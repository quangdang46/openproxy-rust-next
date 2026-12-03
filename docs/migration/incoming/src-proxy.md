# src-proxy — src/proxy.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/proxy.js` (`proxy` default export + `config` matcher) | behavioral-spec — n/a (Next.js middleware) | local | n/a | n/a — `rust-anything bridge` refuses: "exports no functions"; record also impossible (`dashboardGuard` → `next/server`) | BLOCKED |

Notes: Agent-14. 55 LOC Next.js middleware (`export default async
function proxy`). Flow: `9r_mimo_login` cookie + `isAuthenticated`
(dashboardGuard → next/server + localDb + machineId) gates a forged-
cookie early return that clears the cookie via `dashboardProxy`; login-
path anomaly `console.log`; session cookie → `sessionFromRequest` /
`isMimoTakeoverPath` / `isAccountProxyPath` → `runTakeover` /
`proxyAccountRequest` (live upstream fetch) → `attachSessionCookie`;
expired cookie → clear + `dashboardProxy`. Every branch is Request/
Response + network + dashboard-auth IO — nothing pure is exported
(`config.matcher` is data, not a function).

Evidence: bridge finds no exported functions (default export not in the
function-export contract; plan lists `exports: 0`), and the module is
unimportable under plain Node anyway (`src/dashboardGuard.js` imports
`next/server`). No crate created. Orchestrator: middleware is
framework-bound — keep JS permanently unless the Rust runtime owns the
edge layer; the portable nuggets (`/^\/(fe\/|pass)/` path test,
cookie-clearing header string) are trivially re-derivable later.
