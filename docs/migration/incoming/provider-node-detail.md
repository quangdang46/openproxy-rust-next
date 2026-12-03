# provider-node-detail — src/app/api/provider-nodes/[id]/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/provider-nodes/[id]/` (`PUT`,`DELETE` js_only; base-URL sanitize helper ported, not an original export) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: PUT/DELETE await params + request.json() and call `@/models` DB layer → js_only. Pure sanitize block (route.js:33-49: trim, strip one trailing `/`, strip `/messages` or `/embeddings` suffix per node type) ported as extra native export `sanitizeProviderNodeBaseUrl`; verified by reading only. `enable` must NOT be run — `exports` is empty (helpers are extra native exports, not original module API).
