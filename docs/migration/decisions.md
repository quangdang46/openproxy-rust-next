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

## ADR-0003: Next.js route handlers need a Response contract

- `rust-anything record` serializes return values as JSON; a Next.js
  `Response` records as `{}`, so status/headers/body are unverifiable.
- Route-handler units (`src/app/api/**/route.js`) must either be bridged
  with a `{status, headers, body}` contract or kept in TS until the Rust
  runtime owns the HTTP layer.
- Status: proposed — validate on the first route-handler port attempt.

## ADR-0004: jsconfig aliases mirrored into tsconfig.json

- rust-anything's resolver reads `tsconfig.json` `paths` only; 9Router
  uses `jsconfig.json`. A minimal `js/9router/tsconfig.json` mirrors the
  same `paths` (`@/*`, `open-sse*`) so `record` resolves aliases.
- TypeScript is not a project dependency, so Next.js ignores it.
- Status: accepted (verified: record resolves `@/shared/...` correctly).

## ADR-0005: rust-anything build/gate need absolute crate paths on Windows

- `rust-anything build rust/<crate>` and `rust-anything gate rust/<crate>`
  fail with "manifest path does not exist" when given a relative path on
  Windows; passing the absolute crate directory works.
- Workaround: always pass the absolute path (e.g.
  `rust-anything gate "C:/.../rust/<crate>"`).
- Status: accepted (verified on `rust/sse-utils`).

## ADR-0006: True-source migration plan adopted (owner directive 2026-12-02)

- Owner supplied `ChatGPT-Migration Rust OpenProxy True Source` plan,
  vendored at `docs/migration/true-source-migration-plan.md`.
- Supersedes/refines earlier port-format assumptions: end state is
  `crates/` (ALL Rust source, domain/application/infrastructure/
  protocols/interfaces/shared crates) + `web/` (OpenProxy UI only,
  calls Rust HTTP API). `rust/*` rust-anything crates are migration
  INPUTS, not the target architecture — no superficial renames.
- Phased execution: P0 audit -> P1 Cargo workspace -> P2 real crates ->
  P3 OpenProxy runtime integration -> P4 agent-first CLI/API -> P5 UI
  completion -> P6 legacy removal -> P7 verification.
- Agent-first CLI is non-negotiable: every dashboard use case needs a
  CLI/API equivalent on the same application services.
- `GOAL.md` left unchanged per its own change-control rule; this ADR +
  the vendored plan carry the directive for agents.
- Status: accepted (owner-supplied).
