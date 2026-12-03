# src-store — src/store/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/store/` (7 Zustand store modules, 0 function exports) | behavioral-spec — n/a (browser frontend state) | local | no (pending enable) | n/a — `bridge` refuses: unit exports no functions | BLOCKED |

Notes: Assigned to agent-11. 205 LOC across `headerSearchStore.js`,
`index.js`, `notificationStore.js`, `providerStore.js`,
`settingsStore.js`, `themeStore.js`, `userStore.js`. Plan marks platform
`browser`, external dep `zustand`; `exports: 0`, `bridgeable: 0`.
`rust-anything bridge` refuses ("exports no functions") — the stores are
Zustand `create()` hooks (objects, not functions) plus a module-level
`applyTheme` DOM helper and `fetch("/api/...")` calls. This is
dashboard frontend state (React client components): outside the Rust
backend port scope per AGENTS.md ("Frontend/dashboard code" stays JS).
Even the pure-looking reducers (`addProvider`/`updateProvider`/
`removeProvider` in providerStore.js:727-740) are closures over Zustand
`set`/`get` — not JSON-bridgeable functions. No crate created; nothing
faked. Orchestrator: mark permanently JS-side; if the dashboard is ever
reimplemented this unit is replaced wholesale, not ported piecemeal.
