# suggested-models — src/app/api/providers/suggested-models/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/suggested-models/` (`GET` — js_only; `filters.js` `FILTERS` not bridgeable) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only) | PARTIAL |

Notes: `route.js` `GET` (:6) does `fetch(url)` + `NextResponse.json` — IO, correctly js_only. `filters.js` exports `FILTERS`, an object of 6 filter functions (`openrouter-free`, `opencode-free`, `opencode-go`, `mimo-free`, `minimax-code`, `airforce-free`, `nous-free`) — bridge rejects it ("exports no functions"; object export). These filters ARE the unit's portable logic (~55 LOC, pure array→array transforms; `nous-free` delegates to already-RUST_PASS `rust/nous` `normalizeNousFreeModels`). Strong real-API follow-up candidate: `apply_filter(type, models)` with `nous-free` delegating to rust/nous. Route itself stays JS regardless (fetch + NextResponse).
