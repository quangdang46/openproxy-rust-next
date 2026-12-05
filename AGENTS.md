# AGENTS.md — Working Rules

Read `GOAL.md` and this file before starting any work. Also read the
relevant `docs/behavioral-spec/` entries before modifying a module.

## End-state scope (owner directive 2026-12-04)

The deliverable is clean Rust source ported from 9Router — crates may be
restructured into idiomatic form; the rust-anything scaffold artifacts
(`index.cjs`, `rust-anything.json`, `.rust-anything/`) are migration
tooling, not the product. **Do not integrate into `reference/openproxy`**
— the owner migrates the clean source into OpenProxy manually afterward.
js/9router N-API shims are for parity verification during migration only.

## Mission (summary)

Rebuild the complete 9Router JavaScript backend in Rust, integrated into
the OpenProxy product (which keeps its UI). Incremental, module-by-module,
one-way migration managed via focused PRs.

## Non-negotiable rules

1. **Research before code.** Inspect actual source; never guess behavior.
2. **9Router is the behavioral reference.** OpenProxy's existing backend
   is not assumed correct.
3. **One module per PR.** No unrelated changes, no bulk rewrites.
4. **No silent fallback.** After a module migrates, the legacy JS business
   logic is disabled; Rust errors surface as errors.
5. **No duplicate implementations.** Once migrated, JS business logic for
   that module is removed after verification — not kept as a fallback.
6. **Evidence-based docs.** Every behavior claim cites repo, file, symbol,
   and line range where possible. Unverifiable → `UNKNOWN`.
7. **Test behavior, not compilation.** Parity, integration, and regression
   tests must pass; never claim tests passed without running them.
8. **Update tracking docs** (`docs/migration/module-status.md`, relevant
   spec files) in the same PR.
9. **Small, reviewable changes.** Prefer minimal diffs within scope.
10. **Report uncertainties and blockers explicitly.** Do not make
    arbitrary decisions on conflicts; document them.

## Migration workflow (per module)

1. Audit JS source → write/update behavioral spec (`docs/behavioral-spec/`).
2. `rust-anything analyze` on the 9Router reference to rank/plan units.
3. `rust-anything bridge` to scaffold the Rust crate + N-API bindings.
4. `rust-anything record` to capture the JS original's behavior (the
   machine-checkable oracle behind the spec).
5. Port `src/port.rs` in Rust; `rust-anything build`.
6. `rust-anything diff` until every recorded case matches; `rust-anything
   shadow` for side-by-side runs; `rust-anything gate` for DoD.
7. Integrate into JS app; disable legacy JS logic for that module.
8. Run Rust unit tests, JS↔Rust parity tests, integration, regression.
9. Update `docs/migration/module-status.md` and roadmap.
10. Open a focused PR using `.github/pull_request_template.md`.

## Tooling: rust-anything

- CLI `rust-anything` v2.1.0 (npm global). Source pinned at
  `reference/rust-anything` (see `docs/migration/reference-commits.md`).
- Per-unit loop: `analyze → bridge → record → port → build → diff →
  shadow → gate`. Whole-app recording: `app record` / `app replay`.
- Repo skill copy: `.devin/skills/rust-anything/` (also installed globally
  for Claude Code/Codex/Cursor via `rust-anything setup`).
- CAUTION from the tool docs: `record`/`app record`/`diff`/`gate` execute
  the original code once per generated case — run against a copy of the
  project with test credentials only, never production data.
- The behavioral spec remains the contract; rust-anything recordings are
  the executable evidence. A `diff` pass does not replace spec
  verification — it proves recorded cases match.

## What JavaScript may still contain during migration

- Node.js bootstrap
- N-API adapter layer
- Not-yet-migrated modules
- Frontend/dashboard code

## What is forbidden

- Editing `GOAL.md` without owner approval.
- Restoring disabled JS business logic as an implicit fallback.
- Deleting legacy code before the Rust replacement is integrated AND
  verified.
- Inventing source locations, tests, or runtime observations.
- Marking a module `RUST_PASS` without passing acceptance criteria.

## Verification statuses

`VERIFIED` · `PARTIAL` · `UNKNOWN` · `MISMATCH` · `INTENTIONAL_CHANGE` ·
`RUST_PASS`
