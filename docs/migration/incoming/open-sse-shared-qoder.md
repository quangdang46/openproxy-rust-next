# open-sse-shared-qoder — open-sse/shared/qoder/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/` (7 files, 33 exports) | behavioral-spec — qoder area | local | yes (per-file crates) | per-crate diffs (see notes) | PARTIAL |

Notes: Coverage-map fragment. All 7 files now have crates;
`attachments.js` was the last uncovered file (ported in
`rust/qoder-attachments`, diff 135/135 — see `qoder-attachments.md`).

| File | Crate | Status |
|---|---|---|
| `constants.js` | `rust/qoder-constants` | RUST_PASS (diff 248/248, re-verified) |
| `contextTier.js` | `rust/qoder-context-tier` | ported |
| `cosy.js` | `rust/qoder-cosy` | ported |
| `encoding.js` | `rust/qoder-encoding` | ported |
| `queue.js` | `rust/qoder-queue` | ported |
| `sse.js` | `rust/qoder-sse` | ported |
| `attachments.js` | `rust/qoder-attachments` | ported (2/3 exports; see `qoder-attachments.md`) |

Note `src/lib/qoder/` is only re-export shims →
`docs/migration/incoming/lib-qoder-shims.md`.
