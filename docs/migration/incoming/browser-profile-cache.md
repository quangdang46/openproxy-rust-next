# browser-profile-cache — open-sse/services/browserProfileCache.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/services/browserProfileCache.js` (`formatBytes` ported; `pruneProfileCaches` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 43/43 | PARTIAL |

Notes: crate `rust/browser-profile-cache` (bridge format, `port.rs`).

- `formatBytes(bytes)` (:76) — human-readable byte size; ported with
  exact ECMAScript `Number.prototype.toFixed` semantics (half away from
  zero; `js_to_fixed` copied from `rust/provider-pricing/src/port.rs`).
- js_only: `pruneProfileCaches(profileDir)` (:57) — fs-bound cache
  eviction; its napi export was removed by hand (see crate README —
  `rust-anything refresh` would regenerate it).

Evidence: `rust-anything record` + curated `inputs-extra.jsonl`;
`rust-anything diff` **43/43 match**; `.node` built via index.cjs.
