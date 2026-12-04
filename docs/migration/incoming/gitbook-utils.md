# gitbook-utils — gitbook/utils/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `gitbook/utils/` (`markdown.js` — 200 LOC, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. `markdown.js` configures the ReactMarkdown
render pipeline — `remark-gfm`, `rehype-highlight`, `rehype-slug`
plugins, a `PAGE_ICONS` lucide-react icon map, and MDX component
overrides. All React/remark plugin wiring — UI rendering, no portable
business logic, no bridgeable function API (component map constants +
JSX). Stays JS permanently (docs site, out of gateway scope).
