# Behavioral Specification

Authoritative, implementation-independent documentation of 9Router backend
behavior that the Rust implementation must satisfy. See `GOAL.md` for the
mission and `AGENTS.md` for working rules.

## Status values

- `VERIFIED` — confirmed from source and/or tests
- `PARTIAL` — only partially verified
- `UNKNOWN` — insufficient evidence; do not guess
- `MISMATCH` — OpenProxy differs from verified 9Router behavior
- `INTENTIONAL_CHANGE` — deliberate, owner-approved deviation
- `RUST_PASS` — Rust implementation meets this specification

## Structure

Research proceeds in two rounds:

- **Round 1 — Discovery**: inventory modules, dependency graph, entry
  points, critical flows, open questions.
- **Round 2 — Deep Research**: trace each module, write specs, check tests,
  compare against OpenProxy, define acceptance criteria.

## Index

- `00-source-of-truth.md` — research sources and precedence
- `01-cli-behavior/` — startup, config, commands, env, shutdown
- `02-api-behavior/` — OpenAI/Anthropic/Gemini compat, validation, errors
- `03-provider-behavior/` — registry, auth, OAuth, token refresh
- `04-core-engine/` — translation, SSE, tools, routing, fallback, quota
- `05-data-behavior/` — schema, persistence, state
- `06-dashboard-behavior/` — dashboard API, settings
- `07-compatibility/` — CLI/API/provider compatibility
- `08-differences/` — 9Router vs OpenProxy, known deviations

## Spec template

Every behavior entry must record: Behavior ID, description, source
location + commit, trigger, inputs, processing steps, outputs, side
effects, dependencies, error cases, edge cases, test evidence,
OpenProxy comparison, Rust migration requirements, verification status,
unresolved questions.
