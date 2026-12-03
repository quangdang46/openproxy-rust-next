# tunnel-cloudflare — src/lib/tunnel/cloudflare/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/tunnel/cloudflare/` (19 exports, all js_only) | behavioral-spec/01-cli-behavior (no dedicated tunnel spec) | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Whole module is process/fs/network/module-state: `cloudflared.js`
(https download, `child_process.spawn`, pid files, `dlState`/
`cloudflaredProcess`/`unexpectedExitHandler` module state), `manager.js`
(`svc` state, worker `fetch` register, settings DB), `healthCheck.js`
(DNS+fetch probes, timer loop), `pid.js` (fs), `config.js` (env read).
Bridge auto-js_only'd 7 (void returns / callback params / console output);
the other 12 marked js_only by hand with per-export reasons. `shared/`
deps (`state.js`, `dnsResolver.js`, …) are a separate unit — crate
`shared` already exists, also all-js_only. `exports: []`; Err stubs keep
bindings compiling. Gate fails only on `recording`/`behavior`.
