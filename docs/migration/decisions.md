# Architecture Decisions

## ADR-0001: Behavioral reference is 9Router, product is OpenProxy

- Backend behavior is ported from 9Router JS → Rust.
- OpenProxy provides the product shell and UI; its existing backend is
  audited, not trusted as the spec.
- Status: accepted (from project kickoff discussion, 2026-11-19).

## ADR-0002: Migration tooling is `rust-anything`

- Tool: https://github.com/erkamyaman/rust-anything (installed via
  `npm i -g rust-anything`, CLI v2.1.0; source pinned in
  `reference/rust-anything`).
- It provides the record → bridge → port → build → diff → shadow → gate
  loop per unit, plus `analyze`/`map` for whole-repo migration planning
  and `app record`/`app replay` for whole-app CLI recording.
- This replaces hand-rolled parity harnesses: `record` captures the JS
  original's behavior as the test oracle; `diff` replays it against the
  Rust port; `gate` enforces the definition of done.
- `docs/behavioral-spec/` remains the human/agent contract; rust-anything
  recordings are the machine-checkable evidence layer beneath it.
- Status: accepted (owner request, 2026-11-20).
