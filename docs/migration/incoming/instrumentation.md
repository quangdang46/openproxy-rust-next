# instrumentation — src/instrumentation.js (agent-16 assignment)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/instrumentation.js` (`register`) | behavioral-spec/01-cli-behavior/startup-lifecycle.md | local | no (pending enable) | n/a — no crate | BLOCKED → js_only |

Notes: `rust-anything bridge` refuses the unit outright: the only export,
`register()` (`src/instrumentation.js:1-14`), is an async Next.js
instrumentation hook that reads `process.env.NEXT_RUNTIME` and performs
dynamic `import()`s of `@/lib/consoleLogBuffer`,
`open-sse/providers/catalogOverride.js`, `@/lib/modelCatalog/sync.js`.
100% env/IO — nothing pure to record or port. Correct disposition is
js_only forever (or folded into whatever Rust bootstrap replaces the Next
server); no crate was scaffolded. Enable is trivially "safe" in the sense
that there is nothing to enable — leave the JS file as the implementation.
