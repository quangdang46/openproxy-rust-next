# Parallel Port Agent Brief — read fully before starting

You are one of ~20 agents porting 9Router JS units to Rust crates via
`rust-anything`, inside the workspace `/Users/tranquangdang21/Projects/openproxy-rust-next`.

## Layout

- JS source (behavioral reference): `js/9router/` — 9router-app v0.5.116,
  ESM JavaScript, `@/*` → `src/*` alias (tsconfig.json already mirrors it).
- Rust crates: `rust/<crate-name>/` — rust-anything scaffold crates
  (`src/port.rs` = your port, `src/{js,utf16,wire}.rs` = JS-semantics helpers,
  `index.cjs` = JS loader, `cases.jsonl` = recorded oracle).
- `rust-anything` CLI v5.1.1 is on PATH. `js/9router/node_modules` is installed.
- All existing crates' `.node` binaries have been built for this machine —
  `record`/`diff` can execute migrated dependencies.

## Your unit

Assigned unit id(s) are in your prompt. Unit ids are relative to `js/9router`
(e.g. `open-sse/handlers/fetch/`, `src/lib/network/`). Find the plan entry in
`docs/migration/rust-anything-plan.json` (`units[]`, match `id`) for LOC,
readiness, risks, and file list. Read the actual source files BEFORE porting —
never guess behavior. `docs/behavioral-spec/04-core-engine/` has per-area
specs; check for one covering your unit.

## Pipeline (run from workspace root)

```sh
cd /Users/tranquangdang21/Projects/openproxy-rust-next

# 1. Scaffold (skip if rust/<crate>/ already exists — e.g. assigned a
#    pre-bridged crate). Crate name: short-kebab, -rs suffix NOT needed
#    (bridge adds it in crate_name internally; dir name is what you pass).
rust-anything bridge js/9router "<UNIT_ID>" --name <crate-name> -o rust/<crate-name>

# 2. Record the JS oracle (executes the original on generated edge inputs)
rust-anything record rust/<crate-name>
# If record fails on inputs needing IO/network/env, that is expected for
# those functions — mark them js_only in rust-anything.json / port.rs and
# record what IS pure. Do NOT fake recordings.

# 3. Port every exported function in src/port.rs (signatures are generated;
#    keep them, implement bodies). Rules:
#    - JS semantics helpers live in src/js.rs (js_truthy, to_number,
#      to_string, js_typeof…), src/utf16.rs (UTF-16 code-unit indexing —
#      JS strings index UTF-16 units, NOT bytes/chars), src/wire.rs (markers).
#    - Errors: return Err("TypeName: message") matching the JS exception.
#    - No unsafe. No unwrap/expect/panic where the original can throw —
#      return Err. `// INFALLIBLE: <why>` where truly impossible.
#    - Object key order matters: use the js_set_prop/js_delete_prop helpers
#      pattern from existing crates (e.g. rust/translator-concerns/src/port.rs)
#      when mutation order is observable.
#    - Functions needing IO, network, fs, env, timers, process, streams,
#      or mutable module state STAY in JS: mark "js_only" in
#      rust-anything.json exports and leave a thin JS wrapper (see existing
#      crates' README/notes for the convention).

# 4. Build + prove
rust-anything build rust/<crate-name>
rust-anything diff rust/<crate-name>        # must reach N/N
rust-anything bench rust/<crate-name>       # optional but informative

# 5. Definition of done
rust-anything gate rust/<crate-name>        # must pass
```

If `diff` reports `trend.stalled` (3 non-improving edits), stop editing port.rs
and report the remaining mismatches — do not thrash.

If `gate` fails, run the `fix:` hint it prints first.

## Hard rules (from AGENTS.md — violations fail review)

- Evidence-based only: cite `file:line` for behavior claims; unverifiable →
  document `UNKNOWN`, never invent.
- Do NOT edit `GOAL.md`, `AGENTS.md`, `docs/migration/module-status.md`,
  or any file outside your crate dir + your status fragment (below).
- Do NOT run `rust-anything enable`/`disable` — JS rewiring happens later,
  serially, by the orchestrator.
- Do NOT `git commit`, `git push`, or create branches.
- Do NOT modify other crates or js/9router source.
- `record`/`diff`/`gate` EXECUTE the original JS — they run on generated
  inputs only; never feed real credentials or production data.
- Port size gate: port.rs should stay ≤ ~3x the JS unit's logic; if a unit
  is too big, port the exported pure functions and mark the rest js_only
  with a note — partial coverage is acceptable, fake coverage is not.
- Keep `cargo fmt`/clippy clean (gate enforces).

## Status fragment (required)

Write `docs/migration/incoming/<crate-name>.md`:

```markdown
# <crate-name> — <unit id(s)>
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `<unit>` (`<exports ported>`) | behavioral-spec/<area> | local | no (pending enable) | diff <N>/<N>, gate <pass/fail> | <RUST_PASS|PARTIAL|BLOCKED> |

Notes: <1-4 lines: cases recorded, js_only exports + why, mismatches left,
risks, anything the orchestrator must know>
```

## Report back (your final message)

- Unit id(s), crate dir, exports ported vs js_only (names)
- record: cases count; diff: N/N or mismatches; gate: pass/fail + why
- Status you wrote; blockers/UNKNOWNs
- Whether the unit is small enough that `enable` is safe later
