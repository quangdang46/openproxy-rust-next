# combo-presets — src/app/api/combos/presets/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/combos/presets/` (`GET`, `POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-11. 100-LOC route
(`src/app/api/combos/presets/route.js`): `GET` (line 50) previews preset
combo items, `POST` (line 75) creates missing combos. Both do SQLite IO
via `@/lib/localDb` (`getCombos`/`createCombo`/`getProviderConnections`),
`NextResponse.json`, and a live `resolveCursorModels` network fetch for
the cursor source (route.js:13-27). Private helpers `fetchCursorLiveModels`
/`resolvePresetItems`/`parseSource` are unexported; `parseSource` is the
only pure one (membership check against `PRESET_SOURCES`) and the real
preset logic lives in `@/lib/comboPresets` (`buildPresetItems`) — a
different plan unit. All exports js_only; nothing portable here.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server` (Next.js is
not importable in plain Node ESM). Scaffold crate removed; no coverage
faked. Orchestrator: keep JS; preset-building logic belongs to the
`src/lib/comboPresets` unit if/when that is assigned.
