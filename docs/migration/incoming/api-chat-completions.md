# api-chat-completions — src/app/api/v1/chat/completions/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/chat/completions/` (`OPTIONS`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 29-LOC route
(`src/app/api/v1/chat/completions/route.js`). `OPTIONS` (route.js:19)
returns a fixed-header `Response` (platform object, cannot cross the
N-API/JSON boundary). `POST` (route.js:26) awaits
`ensureInitialized()` → `initTranslators()` from
`open-sse/translator/index.js` (module-level `initialized` flag,
route.js:4-13) then delegates the whole request to `handleChat` from
`@/sse/handlers/chat.js` — the entire provider routing/translation/
streaming pipeline. All IO, js_only; nothing pure is exported.

Evidence: `rust-anything record` fails at module load — this unit
does NOT import `next/server`, but the `open-sse` chain dies under
plain Node 26 ESM: `SyntaxError: The requested module
'node-machine-id' does not provide an export named 'machineIdSync'`
(`js/9router/open-sse/shared/machineId.js:1`) — identical to the
blocker agent-09 hit on `src/app/api/v1/embeddings/` (see
`api-v1-embeddings.md`). Environment/packaging gap in the JS
reference; likely affects every unit transitively importing
`open-sse`. Scaffold crate removed; no coverage faked.
Orchestrator: the portable logic is `handleChat` in
`src/sse/handlers/chat.js` + `open-sse` — owned by other plan units;
this route is a thin delegate, keep JS.
