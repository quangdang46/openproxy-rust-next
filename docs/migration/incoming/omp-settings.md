# omp-settings — src/app/api/cli-tools/omp-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/omp-settings/` (`GET`,`POST`,`DELETE` js_only; `has9RouterInYml`+`buildOmpProviderYaml` helpers ported, not original exports) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: All 3 handlers do `child_process.exec` (which/where omp), `fs/promises` under `~/.omp/agent`, optional sqlite `agent.db` write → js_only. Pure helpers ported as extra native exports: `has9RouterInYml` (route.js:47) and `buildOmpProviderYaml` (route.js:53, byte-exact YAML template); verified by reading only. POST's provider-block regex removal stays JS (dynamic regex on file content). `enable` must NOT be run — `exports` is empty (helpers are extra native exports, not original module API).
