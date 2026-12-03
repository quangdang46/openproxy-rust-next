# image-generations — src/app/api/v1/images/generations/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/images/generations/` (`OPTIONS`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-11. 14-LOC route
(`src/app/api/v1/images/generations/route.js`): `OPTIONS` (line 3)
returns a CORS `Response`; `POST` (line 14) delegates to
`handleImageGeneration` (`src/sse/handlers/imageGeneration.js`) —
provider dispatch, request parsing and response streaming, all IO-bound.
Both exports are js_only by the brief's rules; nothing pure is exported.

Evidence: `rust-anything record` fails at module load — the import chain
`@/sse/handlers/imageGeneration.js` → `open-sse` fails under plain Node
(`SyntaxError: node-machine-id does not provide an export named
machineIdSync`, via `open-sse/shared/machineId.js:1`). Scaffold crate
removed; no coverage faked. Orchestrator: keep this route in JS; the
portable logic (if any) belongs to the `src/sse/handlers/imageGeneration`
unit, not this wrapper.
