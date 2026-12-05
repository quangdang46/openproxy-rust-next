# rust/opencode-fingerprint — real-API conversion notes

Unit: `open-sse/utils/opencodeFingerprint.js` → crate
`rust/opencode-fingerprint`. Converted to the real-API + `napi-compat`
pattern (see `docs/migration/real-crate-migration.md` §2/§6/§6a).

## Status: conversion complete for the pure slice (6 of ~11 exports)

Typed API in `src/lib.rs`:

- `fingerprint_tool_key(&str) -> Option<String>` (`None` = JS `""`)
- `conceal_fingerprint_tool_names(&Value) -> Result<ConcealedTools,
  String>` — `ConcealedTools { tools: Option<Value>, map:
  ToolAliasMap }`; `tools: None` = JS identity passthrough
- `append_missing_fingerprint_tools(&Value, flat: bool) ->
  Result<AppendedFingerprintTools, String>` — `{ appended, added }`
  mutation plan (JS adapter pushes `added` onto the caller's array)
- `retarget_tool_choice(&Value, &ToolAliasMap) -> Result<Option<Value>,
  String>` — `None` = untouched
- `alias_history_tool_calls(&Value, &ToolAliasMap) ->
  Result<AliasedHistory, String>` — `{ input: Option<Value>,
  messages: Option<Value> }`, `None` = untouched
- `restore_tool_names(&Value, &ToolAliasMap) -> Result<Option<Value>,
  String>` — `None` = JS identity passthrough
- `ToolAliasMap` — insertion-ordered `[(key, value)]` pairs modeling the
  JS `Map` (non-string keys, last-wins `set`); `TryFrom<&Value>` decodes
  the `$map` wire form.

`src/port.rs` is **always compiled** — it is the real implementation;
the typed API is a thin conversion layer over it. `src/{js,napi}.rs` +
`index.cjs` remain under the non-default `napi-compat` feature.

## Remaining js_only exports (unchanged, stay in JS)

- `applyEnvFingerprint` — `process.env`/`os`-bound `<env>` prompt.
- `applyFingerprintTools` — orchestrator composing the six ported
  exports plus `noteUnavailableTools`.
- `recordRenamedToolNames` / `takeRenamedToolNames` — identity-keyed
  `WeakMap`; cannot be expressed over a value API.
- Const exports `OPENCODE_FINGERPRINT_TOOLS`, `GATED_TOOL_NAME_RE`.

## Documented divergences

- `fingerprint_tool_key` takes `&str`; JS `String(name ?? "")` coercion
  of numbers/booleans/arrays/objects/`$utf16` lone-surrogate strings is
  unrepresentable (recorded cases skipped).
- `flat` is `bool`; JS `js_truthy` on arbitrary values is narrowed
  (real callers pass booleans).
- `retargetToolChoice`/`aliasHistoryToolCalls` corpus entries record
  only `undefined` (the JS wrappers mutate `body` and return nothing),
  so replay verifies must-not-throw (213 smoke cases), not plan values.
- `$set` alias-map args (JS `Set`/`TypeError` paths) are
  unrepresentable in `ToolAliasMap`.

## Verification

- `cargo build` / `cargo test` (default): 9 unit tests pass.
- `cargo build --features napi-compat` + `cargo test --features
  napi-compat`: compat `.node` builds, all tests pass.
- `tests/recorded.rs`: **667/908 replayed, 0 failures, 241 skipped**
  (213 of the replayed are smoke-only).
