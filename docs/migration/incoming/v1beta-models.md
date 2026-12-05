# v1beta-models — src/app/api/v1beta/models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1beta/models/` (0 ported; `OPTIONS`,`GET` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail (behavior only — no recorded cases possible) | PARTIAL |

Notes: Both exports are Next.js route handlers returning `Response`/`Response.json`
— Response objects are not bridgeable and recordings capture `{}` per ADR-0003,
so status/headers/body are unverifiable; the model list derives from the
`PROVIDER_MODELS` JS constant (`@/shared/constants/models` → open-sse config data).
`exports: []`, `OPTIONS`+`GET` in `js_only`; port.rs holds compiling
`Err("js_only: …")` stubs. Every gate check passes except `behavior`
(impossible with zero portable exports — same as api-health/vercel-deploy).
Generator bug worked around by hand: `rust-anything refresh` emitted a
non-compiling `get(stdout: String)` binding (`from_json::<&mut String>`);
lib.rs GET + index.cjs were rewritten to the api-combos `effects` pattern
(`GET: [[], [], true]`). Do NOT enable — nothing to switch on.
Consumer test: `tests/unit/gemini-native-endpoint.test.js` (imports this route's
GET) — 9/9 pass; JS source untouched.
