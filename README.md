# openproxy-rust-next

Workspace for rebuilding the 9Router JavaScript backend in Rust and
integrating it into the OpenProxy product.

## Documents

| File | Purpose |
|------|---------|
| `GOAL.md` | Long-term objective and final architecture |
| `AGENTS.md` | Mandatory rules for every agent/contributor |
| `docs/behavioral-spec/` | Authoritative backend behavioral specification |
| `docs/uiux-spec/` | UI/UX research and requirements |
| `docs/migration/` | Roadmap, module status, reference commits |

## Layout

- `reference/` — pinned clones of 9Router and OpenProxy (local only)
- `js/` — JavaScript baseline and N-API adapters (migration phase)
- `rust/` — Rust crates (migration target)
- `tests/` — fixtures, golden, parity, e2e
- `docs/` — specifications and migration tracking

See `GOAL.md` and `AGENTS.md` before doing any work.
