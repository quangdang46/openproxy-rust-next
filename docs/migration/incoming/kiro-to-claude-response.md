# kiro-to-claude-response — open-sse/translator/response/kiro-to-claude.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/kiro-to-claude.js` (`kiroToClaudeResponse`, `kiroToClaudeNonStreaming`) | behavioral-spec/04-core-engine/kiro-to-claude-response | local | yes | diff 259/259; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/kiro-to-claude-response/oracle.mjs` — a staged copy of the response
translator (register() pulls the whole registry; `entropy.now` replaces
every `Date.now()` call site). Two exports: the streaming
`kiroToClaudeResponse(chunk, state, {now}) -> { response, state }` and the
non-streaming `kiroToClaudeNonStreaming(data, {now}) -> result`. `src/port.rs`
is the real port; the JS module delegates to `rust-runtime/` with
`.kiro-to-claude.orig.js` fallback. No `js_only` exports; `register()`
stays JS.
