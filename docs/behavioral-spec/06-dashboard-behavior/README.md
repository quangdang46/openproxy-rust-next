# 06 — Dashboard & Management API Behavior

Dashboard-facing HTTP API of 9Router: the auth guard (`dashboardGuard` +
`src/proxy.js`), session/JWT handling, and all `/api/*` management
endpoints (settings, keys, providers, combos, models, usage, nodes, proxy
pools, pricing, database export/import, auth, misc).

Reference: 9Router @ `1855aa4`, paths relative to `reference/9router`.
OpenProxy comparison: `reference/openproxy` @ `0cc2282`
(`src/server/api/*`, `src/server/auth`, `src/server/dashboard`).

## Index

- `dashboard-api.md` — guard model, auth/session, endpoint inventory and
  per-endpoint contracts (DASH-*)
- `settings.md` — settings schema, defaults, PATCH semantics, secrets
  handling, side effects (SET-*)

## Scope notes

- `/api/v1/*` (the OpenAI-compatible LLM API) is covered by
  `02-api-behavior/` — NOT here.
- `/api/oauth/*`, `/api/cli-tools/*`, `/api/mcp/*`, `/api/translator/*`,
  `/api/tunnel/*`, `/api/headroom/*`, `/api/pxpipe/*`, media-provider and
  cloud endpoints exist and are auth-gated by the same guard, but their
  internals belong to other spec areas; they are inventoried in
  `dashboard-api.md` §DASH-02 only.
- The dashboard UI itself (`src/app/(dashboard)/**`) is out of scope —
  this spec covers the API surface it consumes.
