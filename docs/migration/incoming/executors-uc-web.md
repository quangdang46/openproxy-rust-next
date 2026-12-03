# executors-uc-web — open-sse/executors/uc-web.js (partial exports)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/uc-web.js` (`listUcImageModels`, `listUcVideoModels` ported; `UcWebExecutor` class js_only) | behavioral-spec — executors area | local | no (pending enable) | diff 2/2 (re-recorded, CRLF stale fingerprint), gate pass after `cargo fmt` | RUST_PASS |

Notes: The two ported exports return static catalog tables — the Rust
port reproduces JS object key order (`{ id, ...spec }` puts `id`
first; none of the keys are canonical array indices so `Object.entries`
yields literal order). `UcWebExecutor` stays js_only: class extending
`BaseExecutor` with async `execute`/`generateMedia` doing cookie
minting, signed URLs and polling — all IO. Gate failed only on `cargo
fmt` drift in `src/port.rs`; formatted, all other items pass,
behavior 2/2.
