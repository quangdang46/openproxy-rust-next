# executors-index — open-sse/executors/index.js (partial exports)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/index.js` (`hasSpecializedExecutor` ported; `getExecutor` js_only) | behavioral-spec — executors area | local | no (pending enable) | diff 35/35 (12 generated + 23 curated); gate hung >25 min in post-record phase (same import-graph hang as `record`) — fmt/clippy/test/build/diff verified manually | RUST_PASS |

Notes: `hasSpecializedExecutor(provider)` is `!!executors[provider]` —
a property read that also sees `Object.prototype` members, so
`"toString"`, `"constructor"`, `"__proto__"`, `"hasOwnProperty"`,
`"valueOf"` all return `true`. The Rust port reproduces this via a
`SPECIALIZED` own-key list plus the `Object.prototype` member set
(port.rs:13+); verified by curated cases covering every alias
(`cu`, `gcli`, `gb`, `mmf`, `veo-free`, `brx`, `qoder-cn`, …) and
prototype keys. `getExecutor` stays js_only: it returns live executor
class instances and mutates `defaultCache`.

Record notes (Windows): importing `executors/index.js` pulls the whole
executor registry; plain `node` record fails on
`node-machine-id@1.1.12` named ESM exports — same issue as
`executors-grok_cli`, solved with `record-hooks.mjs` +
`record-register.mjs` in the crate dir
(`--node-arg "--import=file:///…/record-register.mjs"`). The default
generator produced only 12 all-`false` cases, so
`curated-inputs.jsonl` (23 cases) was added via `--inputs`.
`rust-anything record` writes `cases.jsonl` promptly but then hangs in
the post-case phase on this import graph (>40 min observed); the
processes were killed after `record-part.jsonl`/`cases.jsonl` were
final, so `recorded-from.json` was never written. `diff` still passes
35/35 with no stale-fingerprint warning (nothing to compare against);
re-running `record` to completion on a faster machine would refresh
the fingerprint. `rust-anything gate` hit the same hang (>25 min,
killed); manual equivalents all pass: `cargo fmt --check`,
`cargo clippy --all-targets -D warnings`, `cargo test` (0 unit tests),
`rust-anything build`, `diff` 35/35.
