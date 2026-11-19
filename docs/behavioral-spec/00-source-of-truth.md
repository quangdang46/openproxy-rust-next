# Source of Truth

| Source | Role |
|--------|------|
| 9Router source | Determines original behavior |
| 9Router tests | Confirms behavior |
| 9Router docs | Explains intent and usage |
| OpenProxy source | Rust implementation being audited |
| OpenProxy tests | Reveals mismatches or gaps |
| CLI runtime | Integration-level confirmation |

Rule: if OpenProxy differs from 9Router, it is not automatically a bug —
classify as `MISMATCH`, `INTENTIONAL_CHANGE`, or unresolved until evidence
settles it.
