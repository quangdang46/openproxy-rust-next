# 08 — Difference Audit: 9Router vs OpenProxy

Difference audit between the pinned 9Router JavaScript reference
(`reference/9router` @ `1855aa4`, CHANGELOG head **v0.5.119**) and the pinned
OpenProxy Rust codebase (`reference/openproxy` @ `0cc2282`, crate v0.3.0).

## Documents

| File | Content |
|------|---------|
| [`9router-vs-openproxy.md`](9router-vs-openproxy.md) | Systematic comparison: methodology, version alignment, status of the prior parity audit, confirmed difference inventory, areas verified in-parity |
| [`known-deviations.md`](known-deviations.md) | Per-deviation catalog: behavior, 9router evidence (file:lines), openproxy evidence (file:lines), classification, impact, recommendation |

## Headline findings

- `reference/openproxy/parity-report.md` (151 findings / 122 specs) is
  **historical** — it compared 9router v0.5.50 to an older openproxy. Spot
  verification shows essentially all its P0 items have since landed.
- OpenProxy's embedded 9router catalog snapshot is **v0.5.112**
  (`src/core/model/sources/9router.json`); the pinned reference is **v0.5.119**.
  The v0.5.116→v0.5.119 delta contains the confirmed open differences
  (Synthetic provider, Fable 5.2, Gemini 4 Carbon, `sensenova-intl`,
  `thinking_levels` on `/v1/models`, Claude CLI version auto-tracking,
  bare-`claude-*` OAuth fallback, and more — see the deviation catalog).
- A set of **documented intentional deviations** (security hardening,
  reliability fixes, OpenProxy-only UI/product surfaces) is catalogued so
  future migration work does not "fix" them back into bugs.

## Verification statuses used

`VERIFIED` (in parity, checked) · `MISMATCH` (confirmed difference) ·
`INTENTIONAL_CHANGE` (deliberate, documented) · `PARTIAL` · `UNKNOWN`
(could not verify — do not treat as a gap or as parity).
