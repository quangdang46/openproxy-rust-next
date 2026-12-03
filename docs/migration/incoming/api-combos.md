# api-combos — src/app/api/combos/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/combos/` (`GET`, `POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: `GET`/`POST` are Next.js handlers — getCombos/getComboByName/
createCombo DB IO + request.json + NextResponse. The name-validation regex
lives inside POST (not an export) so no portable surface exists; all js_only.
Gate fails only on the non-empty-recording check.
