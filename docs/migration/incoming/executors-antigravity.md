# executors-antigravity — open-sse/executors/antigravity.js (pure helpers via oracle)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/antigravity.js` (`sanitizeFunctionName`, `stripBlacklisted`, `isImageModel`, `parseImageConfig`, `uuidFromSeed`) | behavioral-spec/04-core-engine | local | no (pending enable) | record 60 cases, diff 60/60, gate pass | RUST_PASS |

Conversion: crate converted to the hybrid real-API pattern
(`src/lib.rs`: `SanitizedName`, `ImageConfig`, `REQUEST_BLACKLIST`, five
typed functions) with the scaffold behind non-default `napi-compat`.
`tests/recorded.rs` replays 60/60 cases, `tests/unit.rs` has 10 tests.
Tests are owner-run per the batch conversion rule; no cargo commands
were executed by the conversion agent.

Notes: the executor file exports only `AntigravityExecutor` (class →
js_only), so the crate bridges a staged copy `oracle.mjs` of the five
pure module-scope helpers (same pattern as `rust/executors-kiro/oracle.mjs`).
`stripBlacklisted` mutates in place and returns nothing — the oracle wraps
it with the `JSON.parse(JSON.stringify(obj))` clone-and-return pattern
(same as `executors-codex`). `uuidFromSeed` uses `node:crypto` sha256,
ported via the `sha2` crate.

Ported LOC ≈ 70 JS → ~135 Rust (`src/port.rs`; JS-semantics helpers in
`src/js.rs`, UTF-16 indexing in `src/utf16.rs`). Notable ports:
`sanitizeFunctionName` works on UTF-16 code units end-to-end (the JS
`[^a-zA-Z0-9_.:\-]` class replaces each surrogate half separately) and
returns `$utf16` markers for ill-formed results; `isImageModel` reproduces
`RegExp.test`'s `ToString(model)` coercion (`/image/i` subsumes the other
two patterns); `parseImageConfig` ports the `/(\d+)x(\d+)$/` suffix parse,
`parseInt`, the `w<=16&&h<=16` fast path, float `gcd`/`%` semantics
(NaN-safe) and the `model.match is not a function` /
`Cannot read properties of null (reading 'match')` TypeErrors;
`uuidFromSeed` reproduces the sha256→v4/variant-bit→dashed-hex pipeline.

js_only ≈ 630 LOC: `AntigravityExecutor` class (fetch/retry/stream
orchestration, antigravity.js:113-588), `buildIdeRequestId` (`Date.now`),
`ANTIGRAVITY_TRANSIENT_*` / `ANTIGRAVITY_REQUEST_BLACKLIST` /
`IMAGE_MODEL_PATTERNS` const tables (consumed only inside the class —
`stripBlacklisted` carries its own copy in the oracle), `AG_DECOY_TOOLS`
data, session/OAuth plumbing. Coverage of the file's *portable* surface:
~100% of deterministic non-IO helpers; overall file coverage ~10% by LOC.
`enable`-safe: the JS file is untouched; crate is additive.
