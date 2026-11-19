# AGENTS.md — Working Rules

Read `GOAL.md` and this file before starting any work. Also read the
relevant `docs/behavioral-spec/` entries before modifying a module.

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
2. Define contracts, dependencies, acceptance criteria.
3. Implement Rust crate + N-API binding (napi-rs).
4. Integrate into JS app; disable legacy JS logic for that module.
5. Run Rust unit tests, JS↔Rust parity tests, integration, regression.
6. Update `docs/migration/module-status.md` and roadmap.
7. Open a focused PR using `.github/pull_request_template.md`.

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
