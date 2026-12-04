# executors-grok-web — open-sse/executors/grok-web.js (pure helpers via oracle)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/grok-web.js` (`buildGrokVideoPayload`, `findGrokVideoUrl`, `parseOpenAIMessages`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 36 cases, diff 36/36, gate pass | RUST_PASS |

Notes: the executor file exports only `GrokWebExecutor` (class → js_only),
so the crate bridges a staged copy `oracle.mjs` of the three self-contained
module-scope helpers (same pattern as `rust/executors-kiro/oracle.mjs`).

Ported LOC ≈ 70 JS → ~210 Rust (`src/port.rs`; JS-semantics helpers in
`src/js.rs`, UTF-16 indexing in `src/utf16.rs`). Notable ports:
`buildGrokVideoPayload` reproduces object destructuring (the V8
`Cannot destructure property 'prompt' of 'object null' as it is null.`
TypeError, primitives/arrays boxing to `undefined` props), the
`^\d{1,2}:\d{1,2}$` aspect-ratio gate, `Number(duration)` coercion via
`js::to_number`, and the raw `prompt` passthrough (markers preserved);
`findGrokVideoUrl` ports the capped (9) deep JSON walk incl. nested
`JSON.parse` of stringified payloads, the `/\.mp4(\?|#|$)/i` test and JS
`Object.values` key order; `parseOpenAIMessages` ports the `for…of`
iteration (strings iterate code points via `js::js_iterate`),
role/content extraction with `developer→system` mapping, the
`messages is not iterable` / `Cannot read properties of null (reading
'role'|'type')` TypeErrors, and the last-user-message un-prefixed join.

js_only ≈ 545 LOC: `GrokWebExecutor` class, `readGrokNdjsonEvents` /
`extractContent` / `buildStreamingResponse` / `buildNonStreamingResponse`
(stream IO), `randomString` / `generateStatsigId` / `randomHex`
(`Math.random` + `crypto.getRandomValues` — nondeterministic), `MODEL_MAP`
(static table consumed only inside the class), TLS/cookie plumbing.
Coverage of the file's *portable* surface: ~100% of deterministic
non-IO helpers; overall file coverage ~11% by LOC. `enable`-safe: the JS
file is untouched; crate is additive.
