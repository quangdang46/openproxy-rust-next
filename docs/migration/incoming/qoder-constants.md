# qoder-constants — open-sse/shared/qoder/constants.js (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/constants.js` (13 function exports) | behavioral-spec — qoder area | local | yes (already enabled) | diff 248/248 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md). `unimplemented!()` hits in port.rs are doc-comment
text only — fully ported. `rust-anything build` had produced a
feature-less cdylib (`.node` failed `ERR_DLOPEN_FAILED` /
"Module did not self-register"); rebuilt correctly with
`cargo build --release --features napi-compat` + copy
`target/release/qoder_constants_rs.dll` → `qoder_constants_rs.node`
(the crate is a converted real-API crate; `napi-compat` is an optional
feature — plain `rust-anything build` does NOT enable it). Re-recorded
248 cases (0 threw), diff 248/248. Fragment previously missing;
module-status.md is the tracking row.
