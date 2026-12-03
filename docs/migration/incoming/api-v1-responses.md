# api-v1-responses — src/app/api/v1/responses/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/responses/` (`OPTIONS`, `POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: `POST` delegates to handleChat (open-sse pipeline). `OPTIONS` returns a
fixed `new Response(null, {headers})` — pure, but a Fetch Response cannot
cross the JSON recording boundary, and `record` cannot even import the module
(node-machine-id UMD bundle breaks named ESM import under Node 26, pulled in
via the chat handler chain). Both js_only. Gate fails only on the
non-empty-recording check.
