# gitbook-app-lang — gitbook/app/[lang]/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `gitbook/app/[lang]/` (`page.js` — 21 LOC, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. Next.js dynamic-route page that renders the
docs index for a language segment — React component + `generateStaticParams`-style data fetch from `gitbook/lib/` (already covered by
`gitbook-content`/`gitbook-constants` crates for its pure parts). UI
layer, no portable logic. Stays JS.
