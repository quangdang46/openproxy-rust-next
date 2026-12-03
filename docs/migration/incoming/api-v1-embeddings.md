# api-v1-embeddings — src/app/api/v1/embeddings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/embeddings/` (`OPTIONS`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-09. 19-LOC route
(`src/app/api/v1/embeddings/route.js`):
- `OPTIONS` (route.js:6) returns `new Response(null, {headers: fixed CORS
  map})` — deterministic but returns a platform `Response` object that
  cannot cross the N-API/JSON boundary; also unrecordable (see below).
- `POST` (route.js:19) is a one-line delegate to `handleEmbeddings` from
  `@/sse/handlers/embeddings.js` — request parsing, provider routing,
  upstream fetch, SSE/JSON response: all IO, js_only.

Evidence: `rust-anything record` fails at module load before any case
runs — importing the route pulls `src/sse/handlers/embeddings.js` →
`open-sse` → `open-sse/shared/machineId.js`, which dies under plain
Node 26 ESM: `SyntaxError: The requested module 'node-machine-id' does
not provide an export named 'machineIdSync'`
(`js/9router/open-sse/shared/machineId.js:1`). This is an environment/
packaging gap in the JS reference itself, not a port defect; it will
likely affect every agent whose unit transitively imports `open-sse`.
Scaffold crate removed; no coverage faked.

Orchestrator: the portable logic is `handleEmbeddings` in
`src/sse/handlers/embeddings.js` — check which plan unit owns it and
whether that unit recorded successfully; if the same import error hit
its agent, the whole embeddings path is BLOCKED on the
`node-machine-id` ESM issue (fix: pin/patch the dep or record under the
Bun runtime the app actually uses).
