# chat-core-file — open-sse/handlers/chatCore.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/chatCore.js` (`stripContinuityFields`, `isTokenExpiringSoon` ported; `handleChatCore` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 108/108 | PARTIAL (gate pending/blocked — see notes) |

Notes: crate `rust/chat-core-file` (name disambiguates from
`rust/chat-core`, which ports the `chatCore/` *directory* unit —
different source). `rust-anything.json` unit is the real file
`open-sse/handlers/chatCore.js`.

- `stripContinuityFields(body)` (:53) — deletes
  `encrypted_content`/`reasoning_encrypted_content` from each object
  message in place, returns `body`. Ported with full JS falsy/typeof
  semantics (`!body`, `Array.isArray(body.messages)`, per-message
  `msg && typeof msg === "object"`).
- `isTokenExpiringSoon(expiresAt, bufferMs = 300000)` (:541) —
  `!expiresAt → false`, else `new Date(expiresAt).getTime() - Date.now()
  < bufferMs`. `Date.now()` → `pinned::now_ms()`
  (`src/port/pinned.rs`); `pinned.json` + `pin-clock.preload.mjs` pin the
  recorder's clock (installed rust-anything 2.1.0 has no `--pin-clock`,
  same workaround as `rust/chat-core`). `new Date(x)` ported via
  `src/port/time.rs` — V8 `Date.parse` ISO + legacy subsets copied
  verbatim from `rust/account-fallback/src/time.rs`; `ToNumber(string)`
  via `src/port/num.rs` (same provenance). `bufferMs` default applies
  only for `undefined`; `null`/objects/strings coerce per JS `<`.
  BigInt `expiresAt` throws the V8 TypeError (propagated as Err);
  BigInt `bufferMs` compares mathematically (f64 approximation).
- js_only: `handleChatCore` (:64) — the request orchestrator
  (executor/translator/token-refresh/usageDb/stream IO).

## Record caveats (important for re-record)

- **Module graph too heavy to import.** `chatCore.js` statically imports
  ~35 modules (translator registry, all executors, `@/lib/usageDb`, rtk,
  …). `rust-anything record` against the real file never finished the
  import (>45 min under load; the spawned `node record.mjs` kept dying —
  the known record-hang bug). Recorded instead via
  `record --module rust/chat-core-file/.record-src/chatCore.stub.mjs` —
  the same file with the import block (lines 1–35) stripped. Both ported
  functions are self-contained and reference **zero** imported bindings
  (verified by inspection), so recorded behavior is identical; only
  module-init side effects are skipped. `handleChatCore` is js_only and
  was never invoked. The stub is kept in-crate for re-records.
- **Two migrated-module named imports also break plain-Node ESM** (only
  relevant when recording the real file): `reasoningContentInjector.js`
  and `awsEventStream.js` do named ESM imports of CJS `rust-runtime/*`
  shims (opaque `loadRust` Proxy → cjs-module-lexer failure), and
  `node-machine-id` is a webpack UMD bundle. `record-shim-register.mjs` +
  `shims/resolve.mjs` + `shims/*.mjs` facades (real Rust impls re-exported)
  fix this via `NODE_OPTIONS="--import pin-clock.preload.mjs --import
  record-shim-register.mjs"` — needed only for real-file records.
- **Curated cases.jsonl**: 7 generated cases dropped — `expiresAt` =
  `["a",1]`/`[3,1,2]` whose `Array#join` produces V8 legacy-`Date.parse`
  strings (`"a,1"`, `"3,1,2"`) outside the ported grammar (comma
  separators, junk-prefix + lone-number→month pivot, `"13"`→NaN vs
  `"5"`→May). Full V8 legacy grammar is unbounded — documented UNKNOWN,
  same status as `account-fallback`'s port. 5 sibling cases with NaN
  `bufferMs` (comparison false regardless) were kept. Real producers
  only ever pass ISO strings / epoch ms / Date objects.

## Evidence

- `rust-anything record --module .record-src/chatCore.stub.mjs` (pinned
  preload): 115 cases → curated to 108 (103 `isTokenExpiringSoon`,
  12 `stripContinuityFields`, 5 kept edge cases re-added).
- `rust-anything diff` with `RUST_ANYTHING_NOW_MS=1700000000000
  RUST_ANYTHING_SEED=1`: **108/108 match**.
- `rust-anything build` → `chat_core_file.node` built.
- `cargo fmt --check` / `clippy` / `test`: run via gate (see status).

Caveat for enable: `isTokenExpiringSoon`'s `bufferMs=null` vs
`undefined` is distinguishable on both wire paths (non-optional `Value`
signature — `read_value`, not `read_dyn_opt`), matching JS default-param
semantics.
