# qoder-encoding — open-sse/shared/qoder/encoding.js (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/encoding.js` (`qoderEncodeBody`) | behavioral-spec — qoder area | local | yes (already enabled) | diff 200/200 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md). Converted real-API crate — `napi-compat` optional
feature; rebuilt via `cargo build --release --features napi-compat`
+ copy `target/release/encoding_rs.dll` → `encoding_rs.node` (plain
`rust-anything build` produces a feature-less cdylib that fails
`ERR_DLOPEN_FAILED`). Re-recorded 200 cases (6 threw — JS TypeError
cases skipped at replay per module-status.md), diff 200/200.
`Buffer.from` element coercion divergence documented in
module-status.md (`["a",1]` → `$_T_`).
