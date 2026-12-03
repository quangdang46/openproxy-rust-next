# api-providers-client — src/app/api/providers/client/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/client/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Sole export `GET` (`route.js:78`) is a Next.js route handler —
`request.url` searchParams, `backfillCodexEmails()` + `getProviderConnections()`
DB/OAuth IO, `NextResponse.json`. Pure helpers (`maskName`, `sanitize`,
`sortConnections`, pagination) are module-private, not exports, so nothing
bridgeable exists → all `js_only` per api-health/auth-status convention.
`exports: []`; port.rs holds a compiling `Err("js_only: …")` stub. Every
gate check passes except `recording`/`behavior` (impossible with zero
portable exports). `enable` must NOT be run.
