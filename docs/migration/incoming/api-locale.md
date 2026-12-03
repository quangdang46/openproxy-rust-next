# api-locale — src/app/api/locale/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/locale/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-09. Single export `POST(request)`
(`src/app/api/locale/route.js:5`): parses `request.json()`, validates via
`isSupportedLocale`/`normalizeLocale` from `@/i18n/config`, then writes a
cookie via `next/headers` `cookies()` and returns `NextResponse.json`.
Every step is framework IO — the function cannot run outside a Next.js
request context, so it is js_only by the brief's rules (env/request/cookies).

Evidence: `rust-anything bridge` scaffolded fine (1 export), but
`rust-anything record` cannot even import the module — `next/*` is not
resolvable in plain Node (`ERR_MODULE_NOT_FOUND:
js/9router/node_modules/next/server`; same class of failure as the other
route units). The pure locale logic (`normalizeLocale`,
`isSupportedLocale`, `LOCALE_COOKIE`) lives in `src/i18n/config.js`,
which is a different plan unit (`src/i18n/`, status `caution`, 7 exports) —
not assigned to agent-09. Scaffold crate removed; no coverage faked.
Orchestrator: this unit should stay JS permanently unless the dashboard
migration replaces the Next route layer; the portable logic belongs to
the `src/i18n/` unit.
