# mitm-cert — src/mitm/cert/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/mitm/cert/` (9 exports detected — 0 ported, 9 js_only) | n/a (CJS IO module) | local | no (pending enable) | record 0 cases, diff n/a, gate fail (recording+behavior only) | js_only |

Notes: CommonJS unit (`module.exports`, bridge detected exports anyway).
Every export is IO/crypto-bound: `generateCert`/`generateRootCA`/
`generateLeafCert`/`loadRootCA`/`isCertExpired` touch `MITM_DIR` files,
node-forge key/cert objects (not JSON-portable), RSA keygen, `Math.random`,
`Date.now`; `checkCertInstalled`/`installCert`/`uninstallCert`/`getCertForDomain`
add `child_process` (`security`, `certutil`, sudo helpers). Bridge
auto-marked 4 js_only (prints/void/clock); I marked the remaining 5.
Import-cycle note in plan (src/mitm/, src/mitm/dns/, src/mitm/handlers/)
is moot — nothing portable. Do NOT `enable`.
