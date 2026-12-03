# videos-extensions — src/app/api/v1/videos/extensions/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/videos/extensions/` (`OPTIONS`,`POST` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: Same shape as existing videos/generations precedent: OPTIONS bare Response (ADR-0003) + POST → handleVideoCreate IO. exports:[], OPTIONS+POST js_only; gate fails only on empty recording. Do NOT enable.
