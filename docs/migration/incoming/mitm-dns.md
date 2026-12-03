# mitm-dns — src/mitm/dns/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/mitm/dns/` (`dnsConfig.js`: all 10 function exports js_only; `TOOL_HOSTS` data ported as `toolHosts`) | behavioral-spec/05-data-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: CJS module is entirely process/fs-bound — execSync/spawn sudo+DNS flush, fs hosts-file R/W, env-derived IS_WIN/HOSTS_FILE, `../logger`, `../winElevated.js`. Bridge auto-js_only'd the 4 void fns; I moved the other 6 with IO reasons. `TOOL_HOSTS` constant (from shared/constants/mitmToolHosts.js) ported as extra export `toolHosts` with source key order. `normalizeHostsContent` is dead code in JS — not ported. `enable` must NOT be run — `exports` is empty (helpers are extra native exports, not original module API).
