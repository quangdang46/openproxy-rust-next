# OpenProxy Rust Migration — GOAL

This document defines the long-term objective and final architecture of this
repository. It is a directional document: changes to the goal itself require
explicit owner approval. Agents must not edit this file during ordinary work.

## Mission

**Rebuild the complete 9Router JavaScript backend in Rust while preserving its
original behavior and compatibility, using the existing OpenProxy project as
the final product foundation and UI.**

The final product remains **OpenProxy**, not a new 9Router clone.

## Sources of Truth

| Source | Role |
|--------|------|
| 9Router (`reference/9router`, https://github.com/decolua/9router) | Primary reference for backend behavior. Source of truth for existing business logic and CLI behavior. Do not assume OpenProxy's current backend is behaviorally correct. |
| OpenProxy (`reference/openproxy`, https://github.com/quangdang46/openproxy) | Foundation for the final product. Preserve and evolve its UI/dashboard. Audit backend behavior against 9Router. Reuse suitable Rust infrastructure and architecture. |
| Behavioral Specification (`docs/behavioral-spec/`) | Authoritative documentation of expected behavior that Rust must satisfy. |
| UI/UX Specification (`docs/uiux-spec/`) | Inventory and requirements for UI/UX capabilities. |

When source behavior is unclear, investigate it and document uncertainty
(`UNKNOWN`) instead of inventing behavior.

## Backend Migration Strategy

Incremental, module-by-module, one-way migration:

1. Research and document the behavior of each module.
2. Define contracts and acceptance criteria.
3. Implement the selected module in Rust.
4. Expose it to the existing JavaScript runtime via N-API / napi-rs.
5. Immediately integrate the Rust implementation into the JS application.
6. Disable the corresponding legacy JavaScript business logic — no silent
   fallback to old JS on Rust errors.
7. Run unit, parity, integration, and regression tests.
8. Submit a focused Pull Request; review and merge only after checks pass.
9. Proceed to the next module.

Migration flow:

`JS → Rust → N-API integration → Disable legacy JS logic → Tests → PR → Review → Merge`

Do not maintain duplicate JS and Rust business logic after a module migrates.

JavaScript may temporarily remain for:

- Node.js bootstrap
- N-API adapters
- Modules not yet migrated
- Existing frontend/dashboard code where applicable

The final objective eliminates the JavaScript backend and N-API dependency
entirely.

## Final Architecture

### Rust Backend

Port the complete 9Router backend behavior, including:

- CLI and runtime lifecycle
- HTTP/API gateway
- OpenAI, Anthropic, and Gemini compatibility
- Provider registry and execution
- Authentication and OAuth
- Token refresh and credential management
- Request and response translation
- Streaming and SSE
- Tool calling and reasoning
- Model resolution
- Routing and account selection
- Fallback and retry
- Rate limiting and quota
- Usage tracking
- Database and persistence
- Configuration management
- Dashboard management APIs

This list is an initial inventory, not a restriction. Research the original
source to identify all remaining backend functionality.

### OpenProxy Frontend

- Keep the existing OpenProxy UI as the frontend foundation.
- Do not replace it with the 9Router UI.
- Research 9Router UI/UX functionality and implement useful missing
  capabilities inside the OpenProxy UI, preserving its design language.

## Owner Directives (2026-12-01)

The following were added by the project owner and are part of this goal:

1. **UI target is OpenProxy, not 9Router.** The UI to integrate with is
   `reference/openproxy/web` (the OpenProxy Astro dashboard sidecar). The
   9Router dashboard (`js/9router/src`) is a behavioral reference only —
   it is NOT the UI being extended. All UI work lands in
   `reference/openproxy/web`.

2. **Wire the Rust ports into the OpenProxy product.** The `rust/*`
   crates ported from 9Router `open-sse` must be integrated into the
   OpenProxy application (`reference/openproxy`: its Rust backend in
   `src/` plus the `web/` sidecar), so the dashboard exercises the
   migrated logic end-to-end — not only through the `js/9router`
   N-API adapter path.

3. **Feature parity into OpenProxy UI.** Where the OpenProxy UI lacks
   features that the 9Router UI has, implement them inside the OpenProxy
   UI, preserving its design language.

4. **Migrate port-format crates to real dev crates.** The `rust/*`
   crates are currently rust-anything port scaffolding (`src/port.rs`
   JS-semantics engine, `src/js.rs`, `src/wire.rs`, `index.cjs`,
   `cases.jsonl`). They must be restructured into idiomatic Rust crates
   with real domain logic and types — the port format is a migration
   artifact, not the final codebase shape.

## Documentation Requirements

- `docs/behavioral-spec/` — authoritative backend behavioral documentation
- `docs/uiux-spec/` — UI/UX research and requirements
- `docs/migration/` — migration roadmap, module status, dependencies, decisions
- `AGENTS.md` — mandatory working rules for every agent/contributor

Every important behavior must have traceable source evidence and a
verification status:

- `VERIFIED`, `PARTIAL`, `UNKNOWN`, `MISMATCH`,
  `INTENTIONAL_CHANGE`, `RUST_PASS`

Never mark functionality complete because it compiles.

## Pull Request Policy

All migration work goes through small, focused PRs that:

- Address one module or a tightly related group of changes
- Reference its behavioral specification
- Identify dependencies
- Include the Rust implementation and N-API integration
- Disable the replaced JavaScript business logic
- Include relevant tests and documentation updates
- Pass CI and be reviewed before merging

No uncontrolled repository-wide rewrites. No unrelated module migrations in
one PR. A foundational PR (Rust workspace, contracts, N-API infrastructure,
test harness) comes first.

## Testing Requirements

Every migrated module must pass:

1. Rust unit tests
2. JavaScript-to-Rust parity tests
3. Integration tests
4. Regression tests
5. Relevant end-to-end tests

Test behavior, not just compilation. Pay special attention to OAuth
lifecycle, token refresh, HTTP status codes/headers, streaming event order,
SSE termination, tool calls, error propagation, retry/fallback, concurrency,
cancellation, and persistence/recovery.

The original JS implementation may serve as a test oracle before removal,
but must not remain a runtime fallback after migration.

## Final Definition of Done

- Complete 9Router backend behavior researched and accounted for
- All required backend functionality implemented in Rust
- All migrations passed acceptance criteria; all PRs reviewed and merged
- No JavaScript backend business logic remains
- No Node.js backend runtime or N-API dependency in the final product
- OpenProxy UI fully functional and integrated with the Rust backend
- Missing UI/UX capabilities from 9Router implemented where appropriate
- Integration, regression, and end-to-end tests pass
- Final product builds and runs independently as a Rust-based OpenProxy app

## Reference Commits

Pinned reference commits are recorded in `docs/migration/reference-commits.md`.
Update it whenever a reference is intentionally re-pinned.

Last pinned: see `docs/migration/reference-commits.md`.

## Owner Directive — End State (2026-12-04)

The final deliverable is **clean Rust source ported from 9Router** —
crates structured the way the owner wants, NOT the rust-anything
scaffold/bridge format (`index.cjs`, `rust-anything.json` registries,
`.rust-anything/` artifacts are migration scaffolding, not the product).

- Agents port 9router → Rust and may restructure crates into clean
  idiomatic form as part of "conversion done".
- **Do NOT integrate crates into `reference/openproxy`** — the owner
  will manually migrate the clean source into OpenProxy later and make
  a single commit themselves. Work inside `reference/openproxy` is out
  of scope; do not add path deps, edit its Cargo.toml/src, or commit
  there.
- The js/9router N-API shim wiring exists to verify parity during
  migration; the final product is the Rust backend itself.

## Changes to This Document

`GOAL.md` is approved by the project owner. Agents must propose changes
rather than editing this file during normal work.
