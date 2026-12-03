# deepseek-tui-settings — src/app/api/cli-tools/deepseek-tui-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/deepseek-tui-settings/` (`GET`, `POST`, `DELETE` — all js_only) | behavioral-spec — cli-tools area | local | no (pending enable) | n/a | PARTIAL |

Notes: All exports are fs/exec IO (`~/.deepseek/config.toml` read/write, `which deepseek`, `resolveCliApiKey`). Private pure helpers exist (`parseToml`, `build9RouterConfig`, `has9RouterConfig`) but are not exported so rust-anything cannot record them; they stay inside the JS route regardless. Candidate for a future manual-parity port if the route is ever rewritten. Crate `rust/deepseek-tui-settings`, `.node` built.
