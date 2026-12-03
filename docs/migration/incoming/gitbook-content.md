# gitbook-content — gitbook/lib/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `gitbook/lib/` (`loadContent`, `getAllSlugs` — both js_only) | behavioral-spec — gitbook area | local | no (pending enable) | n/a (no recordable pure exports) | PARTIAL |

Notes: Both exports are pure filesystem IO (`fs.existsSync`/`readFileSync` under `process.cwd()/content`, `readdirSync`/`statSync` walk) plus `isValidLang`/`DEFAULT_LANG` from `@/constants/languages` — nothing portable to Rust without fs access. Crate scaffolded at `rust/gitbook-content`, `.node` built, all exports marked js_only. Enable is safe later only as a no-op; effectively this unit stays JS.
