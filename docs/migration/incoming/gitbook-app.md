# gitbook-app — gitbook/app/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `gitbook/app/` (`layout.js`, `page.js` — 43 LOC, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. Next.js App Router files for the docs site —
`layout.js` is a React server component (metadata + `<html>` shell,
Google-Fonts preconnect), `page.js` is a meta-refresh redirect to the
default language. UI/routing layer, zero portable logic, no exported
function API. `gitbook/` is the published documentation site — out of
the gateway migration scope; stays JS/Next permanently.
