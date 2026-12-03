# executors-perplexity_web — open-sse/executors/perplexity-web.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/perplexity-web.js` (`parseOpenAIMessages`, `buildQuery`, `formatToolsHint`, `sessionKey`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 248/248, gate pass | RUST_PASS |

Notes: Re-recorded (stale hash): 248 cases — buildQuery 212,
parseOpenAIMessages/formatToolsHint/sessionKey 12 each. Ported all four
pure exports with full UTF-16-unit fidelity (`charCodeAt`/`trim`/`slice`
operate on code units; `js::utf16_string` carries lone surrogates).
Notable semantics reproduced: `sessionKey` FNV-1a uses
`(hash * 0x01000193) >>> 0` — a *float* multiply that exceeds 2^53 and
rounds before ToUint32 (NOT `Math.imul`/wrapping_mul — verified against
the oracle); `buildQuery` implements a `JSON.stringify` subset incl.
lone-surrogate escaping and the 96000-unit tail slice;
undefined/null property reads throw the exact V8 TypeErrors.
js_only: `buildPplxRequestBody` (`crypto.randomUUID` ×2 + `Intl`
timezone) and `PerplexityWebExecutor`. ~620-line port.rs. `enable`-safe
for the four exports.
