# executors-deepseek-web-oracle — open-sse/executors/deepseek-web.js (remaining pure helpers)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/deepseek-web.js` (`resolveModelOptions`, `parseDeepSeekErrorPayload`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 101 cases, diff 101/101, gate pass | RUST_PASS |

Notes: `deepseek-web.js` is already partially covered —
`rust/executors-deepseek_web` ports `extractUserToken`/`messagesToPrompt`
(the JS file delegates to the Rust shim), and `rust/deepseek-web` +
`rust/deepseek-stream-format` cover the done-terminator/stream-format
helpers. This crate stages the two remaining pure module-scope helpers via
`oracle.mjs` (same pattern as `rust/executors-kiro/oracle.mjs`) because the
source file exports only the class + the two already-delegated functions.

Ported LOC ≈ 30 JS → ~105 Rust (`src/port.rs`; JS-semantics helpers in
`src/js.rs`). Notable ports: `resolveModelOptions` reproduces
`(model || "").toLowerCase is not a function` for truthy non-strings,
Unicode `toLowerCase`, the `pro|expert`/`r1|think|reason`/`search`
substring gates and strict `=== true` body flags;
`parseDeepSeekErrorPayload` ports the `typeof === "number"` code check
(incl. `$num` markers and `-0 === 0`), the `msg`→`data.biz_msg` string
fallback and the `DeepSeek error ${code}` template.

js_only ≈ 1020 LOC: `DeepSeekWebExecutor` class, `transformSSE` /
`collectSSEContent` (async stream transforms), `solvePow` /
`generateFakeCookie` (randomness/crypto), `acquireAccessToken` /
`createSession` / `deleteSessionOnDeepSeek` / `getPowChallenge` (network),
`errorResponse` (Response object), `evictOldest` (Map mutation),
`buildToolAwareOpenAIResult` (stream assembly).

Coverage of the file's *portable* surface: now ~100% of deterministic
non-IO helpers across the three crates; overall file coverage ~3% by LOC —
the SSE/PoW/session orchestration stays JS permanently. `enable`-safe:
the JS file is untouched; crate is additive.
