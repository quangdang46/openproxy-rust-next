# `open-sse/utils/opencodeFingerprint.js` — OpenCode free-tier fingerprint

Source: `js/9router/open-sse/utils/opencodeFingerprint.js` (511 lines, 10
function exports + 2 const exports).
Port: `rust/opencode-fingerprint` (`opencode-fingerprint-rs` N-API crate).
Adapter: `opencodeFingerprint.js` delegates the 6 pure sync exports; the
`<env>` prompt and WeakMap orchestrators stay JS-side.

Consumers: `open-sse/executors/opencode.js`, `open-sse/handlers/chatCore/*`,
`open-sse/translator/index.js`, `open-sse/utils/stream.js`.

The module mirrors two upstream gates on the OpenCode free lane (live probes
2026-10-26): request `tools[]` must carry OpenCode's verbatim `read`/`shell`
definitions or the call is answered 403/429; the system prompt must carry the
CLI's `<env>` marker. Transport is a third gate in `opencodeTlsClient.js`.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `fingerprintToolKey(name)` | `String(name ?? "").trim()`; returns the trimmed name when it is exactly `"read"`/`"shell"`, else `""`. | **Ported** |
| `concealFingerprintToolNames(tools)` | Non-array/empty → `{tools: input, map: empty Map}` (identity). Otherwise renames gated (`/terminal/i`) and fingerprint-colliding tools, returns `{tools: new array, map: alias→sent-name-or-key Map}`. | **Ported** |
| `appendMissingFingerprintTools(tools, flat)` | Pushes verbatim `read`/`shell` defs for fingerprint names not already declared; returns appended name list. **Mutates `tools`.** | **Ported as plan** |
| `retargetToolChoice(body, map)` | Rewrites `body.tool_choice` (`name` or `function.name`, trimmed) to the alias when the inverted map hits a **truthy** alias. **Mutates `body`.** | **Ported as plan** |
| `aliasHistoryToolCalls(body, map)` | Rewrites `body.input[]` `function_call` items and `body.messages[].tool_calls[].function.name` through the inverted map — **no truthiness check** on the alias (falsy aliases still apply). **Mutates `body`.** | **Ported as plan** |
| `restoreToolNames(payload, map)` | Recursively restores caller spellings in Claude `content_block_start`/`content[]`, OpenAI `choices[].delta|message.tool_calls`, Responses `output[]`/`item`; recurses into arrays only. Returns `payload` itself when nothing changed. | **Ported** (passthrough sentinel) |
| `applyEnvFingerprint(body, flat, opts)` | Appends `ENV_FINGERPRINT_PROMPT` (embeds `process.platform`, `os.tmpdir()`, `process.cwd()` captured at module load) to `instructions`/`system`/first system message. Fail-open `try/catch`. | **js_only** — env-bound |
| `applyFingerprintTools(body, flat, opts)` | Orchestrator: conceal → append → retarget → aliasHistory → noteUnavailableTools → applyEnvFingerprint → `tool_choice="auto"` default → `recordRenamedToolNames`. | **js_only** — calls js_only + WeakMap |
| `recordRenamedToolNames(body, map)` / `takeRenamedToolNames(body)` | Module-level `WeakMap` keyed on body identity. | **js_only** — object identity |
| `OPENCODE_FINGERPRINT_TOOLS`, `GATED_TOOL_NAME_RE` | Const exports (`["read","shell"]`, `/terminal/i`). | JS literals |

## Bridge conventions (new for this unit)

- **Mutation plans.** The originals mutate `body`/`tools` in place; the port
  returns plans instead: `appendMissingFingerprintTools` → `{appended, added}`,
  `retargetToolChoice` → `null` | new `tool_choice`, `aliasHistoryToolCalls` →
  `{input, messages}` (`null` = untouched key). `index.cjs` exposes the JS-final
  return for `diff` (appended array / `undefined`) plus `*Plan` variants the
  adapter uses to apply mutations to the caller's real objects.
- **Passthrough sentinel.** `concealFingerprintToolNames` returns
  `{tools: <input>, map}` for non-array/empty input and `restoreToolNames`
  returns its input unchanged when nothing matches — both surface as
  `{"$passthrough":true}` markers; `index.cjs` substitutes the original arg
  (`passField` = `'tools'` / `'result'` per spec).
- **`isFingerprintDefinition`** compares `JSON.stringify(def.parameters)` to the
  verbatim constant via a canonical ordered-key tree (integer-index keys first,
  insertion order after; `undefined`/functions drop, array holes → `null`,
  `NaN`/`Infinity` → `null`, `$bigint` → `TypeError: Do not know how to
  serialize a BigInt`). Description must equal the verbatim string.
- **`canNormalizeInPlace`** requires `parameters.properties` to be a non-array
  object whose declared keys ⊆ the fingerprint's and whose `required` ⊆
  declared — then the tool keeps its name and only `description`/`parameters`
  are replaced.

## Semantic details verified by parity/fuzz

- `toolNameOf`: `tool.name` string with non-blank trim wins (returns the
  **trimmed** name); blank `tool.name` falls through to `tool.function.name`
  (also trimmed, may return `""`). Non-object/array tools → `""`.
- Gated rename runs **before** the fingerprint check on the trimmed name;
  alias sequence `run_command`, `run_command2`, … avoiding `taken` names.
  Fingerprint aliases: `<key>_client`, `<key>_client2`, …
- Duplicate fingerprint keys: the **first** declaration is kept; later tools
  with the same `read`/`shell` key are dropped entirely (not aliased).
- `retargetToolChoice` vs `aliasHistoryToolCalls` differ on falsy aliases:
  retarget requires `if (alias)` truthy; history applies `aliases.get` result
  unconditionally once `has` hits.
- `restoreToolNames` recursion: arrays recurse element-wise; plain objects are
  **not** recursed (only the five known top-level shapes + array elements).
  `choices[]` rebuilds `{...choice}` per choice and only returns it when a
  rename actually happened (`changed` flag); `delta`/`message` holders with
  empty/non-array `tool_calls` are skipped.
- `map` params cross as `$map`; `map.size` gates all four map-taking exports.
  `$set` maps: `has` works, `get` throws `TypeError: map.get is not a function`.

## Verification

- `rust-anything diff`: **908/908** recorded cases (js_only exports filtered
  out of `cases.jsonl` — env/WeakMap-bound).
- `parity-manual.mjs`: **793/793** curated cases orig↔adapter.
- `fuzz-parity.mjs`: **40000/40000** randomized structure-soup checks.
- Consumer tests: `opencode-fingerprint.test.js`,
  `opencode-fingerprint-passthrough-restore.test.js`,
  `opencode-free-tool-choice.test.js` — **53/53**.
- `cargo fmt`/`clippy`/`test` clean.

## Known wire limitations

- Custom `toString`/`valueOf` objects, functions, symbols, prototypes and
  shared object identity cannot cross the JSON+marker codec (same as sibling
  crates); unreachable from real callers.
- `Map` iteration order for `aliasesByOriginal` last-wins is replicated for
  `$map`; exotic non-Map `map` args with a `size` property are not modeled.
