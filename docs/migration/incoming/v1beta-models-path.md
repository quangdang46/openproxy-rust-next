# v1beta-models-path — src/app/api/v1beta/models/[...path]/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1beta/models/[...path]/` (`OPTIONS`, `POST` — both js_only) | behavioral-spec — v1beta/gemini-native area | local | no (pending enable) | n/a | PARTIAL |

Notes: Only exports are OPTIONS (CORS) and POST (full handleChat pipeline + upstream fetch + SSE TransformStream) — IO/streaming, correctly js_only. The file's ~250 LOC of pure helpers (`convertGeminiToInternal`, `transformOpenAISSEToGeminiSSE`, `normalizeGeminiNativeModel`, `buildGeminiNativeUrl`, error-text helpers) are module-private — not exported, so not recordable via rust-anything; they remain inside the JS POST. Distinct from pre-existing `rust/v1beta-models` (unit `src/app/api/v1beta/models/`). Crate `rust/v1beta-models-path`, `.node` built.
