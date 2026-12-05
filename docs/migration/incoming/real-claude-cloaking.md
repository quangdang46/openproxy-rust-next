# rust/claude-cloaking — real-API conversion notes

Unit: `open-sse/utils/claudeCloaking.js` → crate `rust/claude-cloaking`.
Converted to the real-API + `napi-compat` pattern (see
`docs/migration/real-crate-migration.md` §2/§6/§6a).

## Status: partial — 3 of 4 exports typed

Typed API in `src/lib.rs`:

- `extract_claude_session_id_from_user_id(&str) -> Option<String>`
- `decloak_tool_names(&Value, Option<&ToolNameMap>) -> Option<Value>`
- `decloak_stream_chunk(&Value, Option<&ToolNameMap>) -> Option<Value>`
- `ToolNameMap = HashMap<String, Value>` models the JS `Map<string,
  unknown>`; `None` = absent map; `None` return = JS identity passthrough
  (`$passthrough` sentinel).

## Remaining js_only / scaffold-bound exports

- **`cloakClaudeTools`** — deliberately left in the `napi-compat`
  scaffold (`src/port.rs` + `src/napi.rs`). It is entangled with JS
  spread semantics and UTF-16 `$utf16obj` object keys that the typed
  `serde_json::Value` boundary cannot faithfully represent. Converting
  it needs either a `Value`-ordered-map model or accepting documented
  divergences on exotic key shapes.
- **`applyCloaking`** — stays JS-side entirely: needs `crypto.randomBytes`,
  `crypto.randomUUID`, and sha256 — no Rust port exists.
- JS wrapper `js/9router/open-sse/utils/claudeCloaking.js` keeps
  `PASSTHROUGH` sentinel substitution and `$passthrough` marker revival
  in `index.cjs`.

## Documented divergences

- `ToolNameMap` keys/values are plain-JSON `String`/`Value`; JS `Map`
  keys that are `$utf16` (lone-surrogate) strings, numbers, or objects
  are unrepresentable — recorded cases needing them are skipped.
- Non-string `userId` arguments to `extract_claude_session_id_from_user_id`
  (JS returns `null` for non-strings) are unrepresentable in `&str`.
- Body arguments are `&Value`; wire markers *inside* bodies are honored
  by the port exactly as in the scaffold.

## Verification

- `cargo build` / `cargo test` (default): 5 unit tests pass.
- `cargo build --features napi-compat` + `cargo test --features
  napi-compat`: compat `.node` builds, all tests pass.
- `tests/recorded.rs`: **280/980 replayed, 0 failures, 700 skipped**
  (cloakClaudeTools corpus + marker/map-coercion cases).
