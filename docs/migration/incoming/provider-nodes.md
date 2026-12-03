# provider-nodes — src/app/api/provider-nodes/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/provider-nodes/` (`GET`,`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Route handlers call `@/models` `getProviderNodes`/`createProviderNode`
(SQLite) and return `NextResponse` — `js_only` per ADR-0003. POST embeds pure
URL-sanitizing logic (strip trailing `/`, `/embeddings`, `/messages`) but it is
inline in the handler, not exported — stays JS with the handler.
`export const dynamic` is a Next.js directive, not portable.
