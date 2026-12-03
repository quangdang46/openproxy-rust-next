# gen-thinking-inputs — gen-thinking-inputs.mjs

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `gen-thinking-inputs.mjs` (no exports — repo-root generator script) | behavioral-spec/04-core-engine (translator-concerns inputs) | local | n/a | n/a — `rust-anything bridge` refuses: "exports no functions" | BLOCKED |

Notes: Agent-14. 89 LOC root-level dev script: builds
`rust/translator-concerns/inputs-thinking.jsonl` — `applyThinking` cases
with a computed 6th `deps` arg (`caps`, `supportedLevels`, `transportFmt`,
`providerFmt`) from `parseSuffix`/`getCapabilitiesForModel`/
`getThinkingLevels`/`PROVIDERS`. It is one-shot codegen tooling, not
runtime library code; it already ran (inputs-thinking.jsonl exists and
translator-concerns is RUST_PASS). Private `depsFor`/`combos`/`bodies`/
`intents` are not exported. No crate created — nothing portable.
Orchestrator: no action; if the inputs corpus is ever regenerated, run
this script in js/9router as before.
