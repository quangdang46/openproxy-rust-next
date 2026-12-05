# Devin CLI executor — pure helpers

Scope: the six portable module-scope functions of
`js/9router/open-sse/executors/devin-cli.js` migrated to
`rust/executors-devin_cli`. The JS file delegates them to the crate
(`devin-cli.js:27,77,126,129,160,223,753`); the executor class and IO-bound
helpers stay JS. Behavior is recorded by `rust/executors-devin_cli/oracle.mjs`
(a verbatim staged copy of the helpers) with 271 cases in
`rust/executors-devin_cli/cases.jsonl`.

## `rpc(method, params, id)` — VERIFIED / RUST_PASS

- **Source**: `oracle.mjs:11-15` (`devin-cli.js:68-72`). Builds
  `JSON.stringify({jsonrpc:"2.0",method,params}) + "\n"`; `id` is appended
  only when `!== undefined`. Plain JSON `null` is a real id and produces
  `"id":null` (`cases.jsonl`: 19 such cases).
- **Rust**: `rpc(&Value, &Value, Option<&Value>) -> Result<String, String>`
  and `RpcRequest { method, params, id }` with `to_line()`. Key order and
  V8 number/string formatting are preserved.

## `toMcpToolName` / `fromMcpToolName` — VERIFIED / RUST_PASS

- **Source**: `oracle.mjs:20-26` (`devin-cli.js:119-127`). Adds/strips the
  `mcp_` prefix with `String.prototype.startsWith`; non-string receivers
  throw (`name.startsWith is not a function`; null/undefined → V8
  property-read TypeError). Recorded non-string cases are `null`.
- **Rust**: `to_mcp_tool_name(Option<&Value>) -> Result<String, String>` and
  `from_mcp_tool_name(Option<&Value>) -> Result<String, String>`; `None`
  models JS `undefined`.

## `extractClientToolResults(messages)` — VERIFIED / RUST_PASS

- **Source**: `oracle.mjs:30-70` (`devin-cli.js:152-171`). First pass over
  assistant messages: `tool_calls[].function.name || tool_calls[].name` and
  Claude `content[].type === "tool_use"` ids become `Map` entries
  `id → mcp_<name>` (last write wins). Second pass: `role === "tool"` with
  `tool_call_id`, and `role === "user"` `tool_result` blocks with
  `tool_use_id`, write `results[mcpName] = typeof content === "string" ?
  content : JSON.stringify(content ?? "")`.
- **Rust**: `extract_client_tool_results(&Value) -> Result<ClientToolResults,
  String>`, with `ToolIdIndex` (insertion-ordered `Map`) and
  `ClientToolResults::to_value()`. Non-iterable `messages` raises
  `messages is not iterable`.

## `buildPromptText(messages)` — VERIFIED / RUST_PASS

- **Source**: `oracle.mjs:74-123` (`devin-cli.js:252-303`). Per message:
  `String(m.role || "user")`; string content verbatim; array content parts
  `text` / `tool_use` / `tool_result` blocks; assistant `tool_calls` become
  `[Tool call … id=…]` segments joined with the text via `filter(Boolean)`
  and `"\n\n"`; `role === "tool"` rewrites content to a `[Tool result id=…]`
  block. Blank text is skipped; sections are prefixed `[System]` /
  `[Assistant]` / `[Tool]` / `[User]`, joined `"\n\n"`, or `"(empty)"`.
- **Rust**: `build_prompt_text(&Value) -> Result<String, String>` and
  `PromptSection { label, text }`. `null` message/tool-call receivers
  produce the recorded V8 `Cannot read properties of null (reading 'role'
  | 'function')` errors.

## `extractResultText(result)` — VERIFIED / RUST_PASS

- **Source**: `oracle.mjs:128-145` (`devin-cli.js:752-754`). First string of
  `result.content` / `result.text` / truthy `result.message.content`; else
  assistant members of `result.messages` joined with `"\n"` using
  `String(m.content || "")`; else `""`. `null`/`undefined` receivers throw
  reading `'content'`.
- **Rust**: `extract_result_text(Option<&Value>) -> Result<String, String>`;
  `None` models `undefined`.

## Divergences (INTENTIONAL_CHANGE candidates)

- Wire-marker objects (`$undefined`, `$utf16`, `$map`, …) are
  rust-anything transport artifacts; the real API treats them as ordinary
  JSON. No marker cases occur in this corpus.
- JS `String()` on objects with custom `toString`/`valueOf`, BigInt or
  Symbol is unrepresentable in plain JSON. Plain-JSON coercion including
  V8 `Number::toString` is preserved via `js-bridge`.
- JS `Map` identity keys are compared by JSON shape (the corpus never keys
  tool ids on objects).
- The executor class, `resolveDevinBin`, `ensureClientToolsScript`,
  `buildClientToolsMcp`, `CLIENT_TOOLS_MCP_SCRIPT` and
  `resolveWorkspaceCwd` stay JS (fs/env/spawn/stdio orchestration —
  `docs/migration/incoming/executors-devin_cli.md:13-19`).

## Verification

- Recorded corpus: 271 cases (`rust/executors-devin_cli/cases.jsonl`),
  previously diff 271/271 and gate pass; replayed through the typed API by
  `tests/recorded.rs`. Final test execution is owner-run.
- `tests/unit.rs` covers typed domain semantics under-covered by the corpus.
