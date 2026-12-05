# qoder-sse — open-sse/shared/qoder/sse.js (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/sse.js` (`canonicalizeQoderUsage`; `createQoderSseCoalescer` js_only) | behavioral-spec — qoder area | local | yes (already enabled) | diff 12/12 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md). `createQoderSseCoalescer` stays js_only (holds a
ReadableStream controller, TextEncoder and mutable cursor; its
internal call to `canonicalizeQoderUsage` routes through the Rust
export). Converted real-API crate (`napi-compat` feature) — existing
`.node` still loads; re-recorded 12 cases, diff 12/12.
