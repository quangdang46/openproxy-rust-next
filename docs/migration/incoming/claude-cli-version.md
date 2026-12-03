# claude-cli-version — open-sse/utils/claudeCliVersion.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/claudeCliVersion.js` (`getClaudeCliVersion` ported; `setClaudeCliFallback`, `applyClaudeCliVersion`, `ensureClaudeCliVersion` js_only) | behavioral-spec — claude-cli area | local | no (pending enable) | diff 1/1 (re-recorded, CRLF stale fingerprint), gate pass | RUST_PASS |

Notes: `getClaudeCliVersion` returns the cached CLI version string or
`null` before the first lookup. js_only rationale (rust-anything.json):
`setClaudeCliFallback` returns nothing (recording compares return values
only); `applyClaudeCliVersion` checks `instanceof` (class identity does
not survive the bridge); `ensureClaudeCliVersion` is an async network
lookup via injectable `fetchImpl` + `AbortController`/`setTimeout` and
mutates JS-side module state (`current`, `nextCheckAt`, `inflight`).
State caveat documented in `src/port.rs`: the Rust port mirrors
`fallback`/`current` in a `Mutex`, but nothing in Rust writes them yet —
`current` stays `None`, so `get` observes exactly what the original
returns before its first successful lookup. Enabling this export while
the JS-side mutators remain JS would split the state; wire
`setClaudeCliFallback`/`ensureClaudeCliVersion` through Rust (or keep
the whole module JS) before `enable`.
