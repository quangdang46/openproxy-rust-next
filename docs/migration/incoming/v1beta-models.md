# v1beta-models — src/app/api/v1beta/models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1beta/models/` (`OPTIONS`,`GET` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: Route handlers returning Response/Response.json — recordings capture {} per ADR-0003, so even the pure PROVIDER_MODELS→Gemini-list transform is unverifiable through the bridge; the constant itself is a large JS data module. exports:[], OPTIONS+GET js_only; gate fails only on empty recording. Do NOT enable.
