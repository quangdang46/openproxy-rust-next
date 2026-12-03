# api-providers-validate — src/app/api/providers/validate/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/validate/` (`POST`, plus private `probeWebProvider`/`probeMediaProvider`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-09. 647-LOC route
(`src/app/api/providers/validate/route.js`): `POST` reads
`request.json()`, normalizes the provider id, then runs a ~20-case
`switch` of live `fetch` probes (OpenAI-compat `/models`, per-provider
chat completions, grok-web/perplexity-web cookie probes with
`crypto.randomUUID`/`getRandomValues`, qoder credential resolution,
bedrock/nous helpers, vertex SA-JSON checks) and returns
`NextResponse.json({valid, error})`. Private helpers
`probeWebProvider` (route.js:21) and `probeMediaProvider` (route.js:56)
are likewise `fetch`-based with `AbortSignal.timeout(8000)`.

Every code path is network IO + Next.js request/response objects — all
exports are js_only by the brief's rules; nothing pure is exported.
The real reusable logic lives in the imported units
(`open-sse/config/providers.js`, `open-sse/services/qoderModels.js`,
`open-sse/executors/bedrock.js`, `open-sse/services/nous.js`,
`openai-to-commandcode`, `commandCodeHeaders`) which are covered by
their own plan units/crates.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`; the import
chain also pulls `open-sse` which fails under plain Node
(`node-machine-id` has no `machineIdSync` export). Scaffold crate
removed; no coverage faked. Orchestrator: provider-key validation is
inherently a live-network dashboard operation — recommend keeping this
route in JS permanently, or re-expressing it later as a Rust-side
health-check service once the provider crates are enabled.
