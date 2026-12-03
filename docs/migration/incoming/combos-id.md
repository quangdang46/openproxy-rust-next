# combos-id — src/app/api/combos/[id]/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/combos/[id]/` (`GET`, `PUT`, `DELETE` — all js_only) | behavioral-spec — combos area | local | no (pending enable) | n/a | PARTIAL |

Notes: All three handlers are localDb IO (`getComboById`/`getComboByName`/`updateCombo`/`deleteCombo`) + `resetComboRotation` side effects + `await params` — nothing pure exported. `VALID_NAME_REGEX` check is inline in PUT (private). Crate dir `rust/combos-id` (internal crate_name `_id_`), `.node` built.
